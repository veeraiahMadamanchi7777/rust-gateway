use super::syslog::Syslog;
use gw_core::ConfigError;
use gw_kit::ElementReader;
use std::time::SystemTime;

/// Where the message goes. `<File>` follows Apigee Edge's element;
/// `<Stdout>` is this gateway's own, for container logs.
pub enum Destination {
    Syslog(Syslog),
    File(String),
    Stdout,
}

impl Destination {
    /// The destination of a policy, with the element that holds its
    /// `<Message>`.
    pub fn parse<'a>(
        reader: ElementReader<'a>,
    ) -> Result<(ElementReader<'a>, Destination), ConfigError> {
        let cloud = reader.child("CloudLogging");
        if let Some(syslog) = reader.child("Syslog") {
            if cloud.is_some() {
                let problem = "cannot be used together with <Syslog> in one policy";
                return Err(reader.error("CloudLogging", problem));
            }
            return Ok((syslog, Destination::Syslog(Syslog::parse(syslog)?)));
        }
        if cloud.is_some() {
            return Err(reader.error("CloudLogging", "is not supported by this gateway"));
        }
        if let Some(file) = reader.child("File") {
            let name = file.required("FileName")?.to_string();
            return Ok((file, Destination::File(name)));
        }
        match reader.child("Stdout") {
            Some(stdout) => Ok((stdout, Destination::Stdout)),
            None => Err(reader.error("Syslog", "or <File> or <Stdout> is required")),
        }
    }

    /// The line to deliver for a message.
    pub fn frame(&self, message: &str, priority: u8, now: SystemTime) -> String {
        match self {
            Destination::Syslog(syslog) => syslog.frame(message, priority, now),
            _ => message.to_string(),
        }
    }
}
