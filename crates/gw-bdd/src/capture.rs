//! A log sink that keeps what the gateway writes, so a scenario can read
//! the analytics records.

use gw_runtime::LogSink;
use std::sync::Mutex;

#[derive(Default)]
pub struct CaptureLog(Mutex<Vec<String>>);

impl LogSink for CaptureLog {
    fn write(&self, line: &str) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(line.into());
    }
}

impl CaptureLog {
    pub fn lines(&self) -> Vec<String> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
