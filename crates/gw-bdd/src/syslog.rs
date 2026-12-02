//! A syslog server for one scenario: it listens on a loopback port over
//! UDP, TCP or TLS and keeps every line it receives.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::net::{TcpListener, UdpSocket};
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;

type Lines = Arc<Mutex<Vec<String>>>;

pub struct SyslogServer {
    pub port: u16,
    lines: Lines,
    task: JoinHandle<()>,
}

impl Drop for SyslogServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// One certificate for every TLS syslog server of the test run, valid for
/// `localhost` and `127.0.0.1`. The gateway's syslog client is told to
/// trust it, as an operator would add a private certificate authority.
fn acceptor() -> TlsAcceptor {
    static ACCEPTOR: OnceLock<TlsAcceptor> = OnceLock::new();
    let make = || {
        let names = vec!["localhost".to_string(), "127.0.0.1".to_string()];
        let key = rcgen::generate_simple_self_signed(names).expect("a certificate");
        let (cert, key) = (key.cert.pem(), key.key_pair.serialize_pem());
        gw_policies::extension::message_logging::trust_also(cert.as_bytes()).expect("trusted");
        gw_runtime::tls_acceptor(cert.as_bytes(), key.as_bytes()).expect("an acceptor")
    };
    ACCEPTOR.get_or_init(make).clone()
}

async fn read_lines(stream: impl AsyncRead + Unpin, lines: Lines) {
    let mut reader = BufReader::new(stream).lines();
    while let Ok(Some(line)) = reader.next_line().await {
        lines.lock().unwrap().push(line);
    }
}

async fn serve_udp(socket: UdpSocket, lines: Lines) {
    let mut buffer = vec![0u8; 65_536];
    while let Ok((length, _)) = socket.recv_from(&mut buffer).await {
        let text = String::from_utf8_lossy(&buffer[..length]);
        lines.lock().unwrap().push(text.trim_end().to_string());
    }
}

/// Each connection waits `delay` before anything is read from it (before
/// the TLS handshake, with TLS).
async fn serve_tcp(listener: TcpListener, tls: Option<TlsAcceptor>, delay: Duration, lines: Lines) {
    while let Ok((stream, _)) = listener.accept().await {
        let (tls, lines) = (tls.clone(), lines.clone());
        tokio::spawn(async move {
            tokio::time::sleep(delay).await;
            match tls {
                None => read_lines(stream, lines).await,
                Some(acceptor) => match acceptor.accept(stream).await {
                    Ok(stream) => read_lines(stream, lines).await,
                    Err(error) => eprintln!("syslog test server: TLS handshake failed: {error}"),
                },
            }
        });
    }
}

impl SyslogServer {
    /// `protocol` is `UDP`, `TCP` or `TLS`.
    pub async fn start(protocol: &str, delay: Duration) -> SyslogServer {
        if protocol == "UDP" {
            let lines = Lines::default();
            let socket = UdpSocket::bind("127.0.0.1:0").await.expect("a UDP port");
            let port = socket.local_addr().expect("its address").port();
            let task = tokio::spawn(serve_udp(socket, lines.clone()));
            return SyslogServer { port, lines, task };
        }
        SyslogServer::start_tcp((protocol == "TLS").then(acceptor), delay).await
    }

    /// Over TCP, with TLS when `tls` is given.
    pub async fn start_tcp(tls: Option<TlsAcceptor>, delay: Duration) -> SyslogServer {
        let lines = Lines::default();
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a TCP port");
        let port = listener.local_addr().expect("its address").port();
        let task = tokio::spawn(serve_tcp(listener, tls, delay, lines.clone()));
        SyslogServer { port, lines, task }
    }

    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap().clone()
    }

    /// The first line `wanted` accepts, waiting up to three seconds for it.
    pub async fn wait_for(&self, wanted: impl Fn(&str) -> bool) -> Option<String> {
        for _ in 0..300 {
            if let Some(line) = self.lines().into_iter().find(|line| wanted(line)) {
                return Some(line);
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        None
    }
}
