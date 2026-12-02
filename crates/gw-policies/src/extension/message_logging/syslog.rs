//! The `<Syslog>` element: where the server is and how a message is
//! framed for it.

use gw_core::ConfigError;
use gw_domain::SslInfo;
use gw_kit::{ElementReader, JavaDateFormat, TimeZone};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_DATE_FORMAT: &str = "yyyy-MM-dd'T'HH:mm:ss.SSSZ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Udp,
    Tcp,
    /// TCP with TLS (`<SSLInfo><Enabled>true</Enabled></SSLInfo>`).
    Tls,
}

pub struct Syslog {
    pub host: String,
    pub port: u16,
    pub protocol: Protocol,
    /// `<SSLInfo>` when TLS is on: key store, trust store and alias are
    /// resolved against the environment's records.
    pub ssl: Option<Box<SslInfo>>,
    format_message: bool,
    payload_only: bool,
    date_format: JavaDateFormat,
}

/// `<Port>`: 514 unless given; anything but a whole number above zero is
/// `InvalidPort`.
fn port(syslog: ElementReader<'_>) -> Result<u16, ConfigError> {
    let invalid = || syslog.error("Port", "InvalidPort: must be a whole number above 0");
    match syslog.text("Port") {
        None => Ok(514),
        Some(text) => text.parse().ok().filter(|p| *p > 0).ok_or_else(invalid),
    }
}

/// `<Protocol>` (UDP unless given) and `<SSLInfo>`: TLS needs TCP.
fn protocol(syslog: ElementReader<'_>) -> Result<Protocol, ConfigError> {
    let tls = match syslog.child("SSLInfo") {
        Some(ssl) => ssl.bool("Enabled", false)?,
        None => false,
    };
    let named = syslog.text("Protocol").unwrap_or("UDP").to_uppercase();
    match (named.as_str(), tls) {
        ("TCP", true) => Ok(Protocol::Tls),
        ("TCP", false) => Ok(Protocol::Tcp),
        ("UDP", false) => Ok(Protocol::Udp),
        ("UDP", true) => {
            let problem = "InvalidProtocol: syslog over TLS/SSL needs TCP";
            Err(syslog.error("Protocol", problem))
        }
        _ => Err(syslog.error("Protocol", "InvalidProtocol: must be TCP or UDP")),
    }
}

/// Stands where Apigee puts the message processor's UUID.
fn instance() -> &'static str {
    static INSTANCE: OnceLock<String> = OnceLock::new();
    INSTANCE.get_or_init(|| uuid::Uuid::new_v4().to_string())
}

impl Syslog {
    pub fn parse(syslog: ElementReader<'_>) -> Result<Self, ConfigError> {
        let pattern = syslog.text("DateFormat").unwrap_or(DEFAULT_DATE_FORMAT);
        let date_format = JavaDateFormat::parse(pattern);
        let protocol = protocol(syslog)?;
        let ssl = match (protocol, syslog.child("SSLInfo")) {
            (Protocol::Tls, Some(ssl)) => Some(SslInfo::parse(ssl.element()).map(Box::new)),
            _ => None,
        };
        let ssl = ssl.transpose().map_err(|e| syslog.error("SSLInfo", &e))?;
        Ok(Syslog {
            host: syslog.text("Host").unwrap_or("localhost").to_string(),
            port: port(syslog)?,
            protocol,
            ssl,
            format_message: syslog.bool("FormatMessage", false)?,
            payload_only: syslog.bool("PayloadOnly", false)?,
            date_format: date_format.map_err(|e| syslog.error("DateFormat", &e))?,
        })
    }

    /// The line sent to the syslog server, with the prefix the options
    /// ask for. `priority` is the facility and severity score.
    pub fn frame(&self, message: &str, priority: u8, now: SystemTime) -> String {
        if self.payload_only {
            return message.to_string();
        }
        let millis = now.duration_since(UNIX_EPOCH).unwrap_or_default();
        let date = self
            .date_format
            .format(millis.as_millis() as i64, &TimeZone::utc());
        match self.format_message {
            true => format!("<{priority}>1 {date} {} Apigee - - - {message}", instance()),
            false => format!("<{priority}>{date} {message}"),
        }
    }
}
