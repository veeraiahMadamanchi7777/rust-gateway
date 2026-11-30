use super::timestamp;
use gw_core::ConfigError;
use gw_kit::ElementReader;
use std::time::{Duration, SystemTime};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpStream, UdpSocket};

/// How long a log write may take before it is given up.
const WRITE_TIMEOUT: Duration = Duration::from_secs(2);

pub struct Syslog {
    host: String,
    port: u16,
    tcp: bool,
    format_message: bool,
    payload_only: bool,
    date_format: String,
}

/// `<Port>`: 514 unless given; anything but a number above zero is an
/// error.
fn port(syslog: ElementReader<'_>) -> Result<u16, ConfigError> {
    let invalid = || syslog.error("Port", "InvalidPort: must be a whole number above 0");
    match syslog.text("Port") {
        None => Ok(514),
        Some(text) => text.parse().ok().filter(|p| *p > 0).ok_or_else(invalid),
    }
}

/// Where the message goes. `<File>` follows Apigee Edge's element;
/// `<Stdout>` is this gateway's own, for container logs.
pub enum Destination {
    Syslog(Syslog),
    File(String),
    Stdout,
}

impl Syslog {
    pub fn parse(syslog: ElementReader<'_>) -> Result<Self, ConfigError> {
        let tcp = match syslog
            .text("Protocol")
            .unwrap_or("UDP")
            .to_uppercase()
            .as_str()
        {
            "TCP" => true,
            "UDP" => false,
            _ => return Err(syslog.error("Protocol", "InvalidProtocol: must be TCP or UDP")),
        };
        let enabled = |ssl: ElementReader<'_>| ssl.bool("Enabled", false);
        if syslog
            .child("SSLInfo")
            .map(enabled)
            .transpose()?
            .unwrap_or(false)
        {
            return Err(syslog.error(
                "SSLInfo",
                "(syslog over TLS) is not supported by this gateway",
            ));
        }
        Ok(Syslog {
            host: syslog.text("Host").unwrap_or("localhost").to_string(),
            port: port(syslog)?,
            tcp,
            format_message: syslog.bool("FormatMessage", false)?,
            payload_only: syslog.bool("PayloadOnly", false)?,
            date_format: syslog
                .text("DateFormat")
                .unwrap_or(timestamp::DEFAULT_FORMAT)
                .to_string(),
        })
    }

    /// The line sent to the syslog server, with the prefix the options
    /// ask for. `priority` is the facility and severity score.
    fn frame(&self, message: &str, priority: u8, now: SystemTime) -> String {
        let date = timestamp::format(now, &self.date_format);
        if self.payload_only {
            message.to_string()
        } else if self.format_message {
            let instance = format!("gateway-{}", std::process::id());
            format!("<{priority}>1 {date} {instance} Apigee - - - {message}")
        } else {
            format!("<{priority}>{date} {message}")
        }
    }

    async fn send(&self, line: String) -> std::io::Result<()> {
        let address = (self.host.as_str(), self.port);
        if self.tcp {
            let mut stream = TcpStream::connect(address).await?;
            stream.write_all(format!("{line}\n").as_bytes()).await?;
            stream.shutdown().await
        } else {
            let socket = UdpSocket::bind(("0.0.0.0", 0)).await?;
            socket.send_to(line.as_bytes(), address).await.map(|_| ())
        }
    }
}

impl Destination {
    /// Write one message. Errors are returned for the caller to drop:
    /// a log that cannot be written never fails the request.
    pub async fn write(&self, message: &str, priority: u8, now: SystemTime) -> std::io::Result<()> {
        let write = async {
            match self {
                Destination::Syslog(syslog) => {
                    syslog.send(syslog.frame(message, priority, now)).await
                }
                Destination::File(path) => {
                    let mut options = tokio::fs::OpenOptions::new();
                    let mut file = options.create(true).append(true).open(path).await?;
                    file.write_all(format!("{message}\n").as_bytes()).await?;
                    file.flush().await
                }
                Destination::Stdout => {
                    println!("{message}");
                    Ok(())
                }
            }
        };
        tokio::time::timeout(WRITE_TIMEOUT, write)
            .await
            .unwrap_or_else(|_| Err(std::io::ErrorKind::TimedOut.into()))
    }
}
