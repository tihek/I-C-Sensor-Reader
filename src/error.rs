use std::fmt;

#[derive(Debug)]
pub enum MonitorError {
    RequestError(String),
    ParseError(String),
    IoError(String),
}

impl fmt::Display for MonitorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MonitorError::RequestError(msg) => write!(f, "request error: {msg}"),
            MonitorError::ParseError(msg) => write!(f, "parse error: {msg}"),
            MonitorError::IoError(msg) => write!(f, "I/O error: {msg}"),
        }
    }
}

impl std::error::Error for MonitorError {}