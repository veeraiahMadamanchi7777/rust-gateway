use crate::medext_support::fakes::Fakes;
use crate::medext_support::{config_error, fixture, try_build};
use gw_core::{MessageContext, Policy};
use std::sync::Arc;
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, UdpSocket};

/// Build a fixture after filling in its upper-case placeholders.
pub fn logging(name: &str, fill: &[(&str, &str)]) -> Arc<dyn Policy> {
    let mut xml = fixture(&format!("message_logging/{name}.xml"));
    for (placeholder, value) in fill {
        xml = xml.replace(placeholder, value);
    }
    try_build(&xml).unwrap()
}

/// A context whose clock stands at the Unix epoch.
pub fn ctx() -> MessageContext {
    Fakes::default().ctx()
}

fn weather_ctx() -> MessageContext {
    let mut ctx = ctx();
    ctx.request.query.push(("w".into(), "12797282".into()));
    ctx.set("organization.name", "acme");
    ctx.set("apiproxy.name", "weather");
    ctx
}

async fn udp_line(socket: &UdpSocket) -> String {
    let mut buffer = [0u8; 2048];
    let (len, _) = socket.recv_from(&mut buffer).await.unwrap();
    String::from_utf8_lossy(&buffer[..len]).into_owned()
}

const MESSAGE: &str = r#"[3f509b58 tag="acme.weather"] Weather request for WOEID 12797282."#;

#[tokio::test]
async fn syslog_over_udp_carries_the_rendered_message() {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let port = socket.local_addr().unwrap().port().to_string();
    let fill = [("PORT", port.as_str()), ("PROTOCOL", "UDP")];
    let formatted = [fill.as_slice(), &[("FORMAT", "true"), ("LEVEL", "INFO")]].concat();
    logging("syslog", &formatted)
        .execute(&mut weather_ctx())
        .await
        .unwrap();
    let line = udp_line(&socket).await;
    // <priority>version date instance "Apigee - - - " message
    assert!(
        line.starts_with("<14>1 1970-01-01T00:00:00.000+0000 "),
        "{line}"
    );
    assert!(
        line.trim_end()
            .ends_with(&format!(" Apigee - - - {MESSAGE}")),
        "{line}"
    );

    let plain = [fill.as_slice(), &[("FORMAT", "false"), ("LEVEL", "ALERT")]].concat();
    logging("syslog", &plain)
        .execute(&mut weather_ctx())
        .await
        .unwrap();
    let line = udp_line(&socket).await;
    assert_eq!(
        line.trim_end(),
        format!("<9>1970-01-01T00:00:00.000+0000 {MESSAGE}")
    );
}

#[tokio::test]
async fn syslog_over_tcp_sends_one_line_per_message() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let fill = [
        ("PORT", port.as_str()),
        ("PROTOCOL", "TCP"),
        ("FORMAT", "false"),
        ("LEVEL", "ERROR"),
    ];
    logging("syslog", &fill)
        .execute(&mut weather_ctx())
        .await
        .unwrap();
    let (mut stream, _) = listener.accept().await.unwrap();
    let mut received = String::new();
    stream.read_to_string(&mut received).await.unwrap();
    assert_eq!(
        received,
        format!("<11>1970-01-01T00:00:00.000+0000 {MESSAGE}\n")
    );
}

#[tokio::test]
async fn payload_only_sends_just_the_message_with_default_values() {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let port = socket.local_addr().unwrap().port().to_string();
    logging("payload_only", &[("PORT", &port)])
        .execute(&mut ctx())
        .await
        .unwrap();
    assert_eq!(udp_line(&socket).await.trim_end(), "id = unknown key = abc");
}

#[tokio::test]
async fn the_file_sink_appends_a_line_per_request() {
    let path = std::env::temp_dir().join(format!("gw-ml-{}.log", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let policy = logging("file", &[("FILE", path.to_str().unwrap())]);
    policy.execute(&mut ctx()).await.unwrap();
    policy.execute(&mut ctx()).await.unwrap();
    let line = "GET /v1/weather/forecast key=abc\n";
    // The lines are written in the background.
    let written = || std::fs::read_to_string(&path).unwrap_or_default();
    for _ in 0..200 {
        if written().len() >= 2 * line.len() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    assert_eq!(written(), format!("{line}{line}"));
    let _ = std::fs::remove_file(&path);
}

#[tokio::test]
async fn a_destination_that_cannot_be_reached_does_not_fail_the_request() {
    let closed = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = closed.local_addr().unwrap().port().to_string();
    drop(closed);
    let fill = [
        ("PORT", port.as_str()),
        ("PROTOCOL", "TCP"),
        ("FORMAT", "true"),
        ("LEVEL", "WARN"),
    ];
    logging("syslog", &fill)
        .execute(&mut weather_ctx())
        .await
        .unwrap();
    logging("stdout", &[]).execute(&mut ctx()).await.unwrap();
}

#[tokio::test]
async fn a_json_message_that_is_not_json_is_a_fault() {
    let fault = logging("invalid_json", &[])
        .execute(&mut ctx())
        .await
        .unwrap_err();
    assert_eq!(fault.code, "steps.messagelogging.InvalidJsonMessage");
    assert_eq!(fault.status, 500);
}

#[test]
fn deployment_errors_name_the_documented_problem() {
    for (file, error) in [
        ("invalid_protocol", "InvalidProtocol"),
        ("invalid_port", "InvalidPort"),
        ("tls_over_udp", "InvalidProtocol"),
        ("bad_log_level", "logLevel"),
        ("bad_date_format", "DateFormat"),
        ("cloud_logging", "CloudLogging"),
        ("cloud_and_syslog", "cannot be used together"),
        ("no_destination", "<Syslog>"),
    ] {
        let message = config_error(&format!("message_logging/{file}.xml"));
        assert!(message.contains(error), "{file}: {message}");
    }
}
