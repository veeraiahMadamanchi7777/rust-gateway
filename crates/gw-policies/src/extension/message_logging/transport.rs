//! Writes framed lines to a destination, keeping a connection open
//! between messages.

use super::destination::Destination;
use super::syslog::{Protocol, Syslog};
use super::tls;
use super::TlsSetup;
use std::io::{Error, ErrorKind, Result};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncWrite, AsyncWriteExt};
use tokio::net::{lookup_host, TcpStream, UdpSocket};
use tokio_rustls::rustls::pki_types::ServerName;

enum Link {
    Udp(UdpSocket, SocketAddr),
    Stream(Box<dyn AsyncWrite + Send + Unpin>),
}

pub struct Writer {
    link: Option<Link>,
    /// The `<SSLInfo>` options, resolved when the first line was queued.
    tls: Arc<TlsSetup>,
}

/// The server's address; IPv4 is preferred when a name has both.
async fn resolve(syslog: &Syslog) -> Result<SocketAddr> {
    let found: Vec<SocketAddr> = lookup_host((syslog.host.as_str(), syslog.port))
        .await?
        .collect();
    let v4 = found.iter().find(|a| a.is_ipv4());
    let chosen = v4.or(found.first()).copied();
    chosen.ok_or_else(|| Error::new(ErrorKind::NotFound, "the syslog host has no address"))
}

async fn connect(syslog: &Syslog, tls: &TlsSetup) -> Result<Link> {
    let address = resolve(syslog).await?;
    match syslog.protocol {
        Protocol::Udp => {
            let local = if address.is_ipv4() {
                "0.0.0.0:0"
            } else {
                "[::]:0"
            };
            Ok(Link::Udp(UdpSocket::bind(local).await?, address))
        }
        Protocol::Tcp => Ok(Link::Stream(Box::new(TcpStream::connect(address).await?))),
        Protocol::Tls => {
            let name = ServerName::try_from(syslog.host.clone());
            let name = name.map_err(|e| Error::new(ErrorKind::InvalidInput, e))?;
            let options = tls.as_ref().map_err(|e| Error::other(e.clone()))?;
            let connector = tls::connector(options.as_ref())?;
            let tcp = TcpStream::connect(address).await?;
            let stream = connector.connect(name, tcp).await?;
            Ok(Link::Stream(Box::new(stream)))
        }
    }
}

impl Writer {
    pub fn new(tls: Arc<TlsSetup>) -> Self {
        Writer { link: None, tls }
    }

    async fn send(&mut self, syslog: &Syslog, line: &str) -> Result<()> {
        if self.link.is_none() {
            self.link = Some(connect(syslog, &self.tls).await?);
        }
        match self.link.as_mut() {
            Some(Link::Udp(socket, address)) => {
                socket.send_to(line.as_bytes(), *address).await.map(|_| ())
            }
            Some(Link::Stream(stream)) => {
                stream.write_all(format!("{line}\n").as_bytes()).await?;
                stream.flush().await
            }
            None => Ok(()),
        }
    }

    /// Write one line. A connection that has gone away is opened again
    /// once before the error is returned.
    pub async fn write(&mut self, destination: &Destination, line: &str) -> Result<()> {
        match destination {
            Destination::Syslog(syslog) => {
                let reused = self.link.is_some();
                let first = self.send(syslog, line).await;
                if first.is_ok() || !reused {
                    return first;
                }
                self.link = None;
                self.send(syslog, line).await
            }
            Destination::File(path) => {
                let mut options = tokio::fs::OpenOptions::new();
                let mut file = options.create(true).append(true).open(path).await?;
                file.write_all(format!("{line}\n").as_bytes()).await?;
                file.flush().await
            }
            Destination::Stdout => {
                println!("{line}");
                Ok(())
            }
        }
    }

    /// Forget the connection after a failed or timed-out write, and close
    /// it at the end.
    pub async fn close(&mut self) {
        if let Some(Link::Stream(mut stream)) = self.link.take() {
            let _ = stream.shutdown().await;
        }
    }
}
