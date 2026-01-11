use thiserror::Error;

#[derive(Error, Debug)]
pub enum AmpError {
    #[error("Amp CLI not found: {message}")]
    CliNotFound {
        message: String,
    },

    #[error("Process error (exit code {exit_code}): {message}")]
    Process {
        message: String,
        exit_code: i32,
        stderr: String,
        signal: Option<String>,
    },

    #[error("JSON parse error: {message}")]
    JsonParse {
        message: String,
        raw_line: String,
    },

    #[error("Validation error: {message}")]
    Validation {
        message: String,
        field: Option<String>,
    },

    #[error("Operation timed out: {message}")]
    Timeout {
        message: String,
    },

    #[error("Operation was cancelled")]
    Cancelled,

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Settings file error: {0}")]
    SettingsFile(String),
}

impl AmpError {
    pub fn cli_not_found(message: impl Into<String>) -> Self {
        Self::CliNotFound {
            message: message.into(),
        }
    }

    pub fn process(message: impl Into<String>, exit_code: i32, stderr: impl Into<String>) -> Self {
        Self::Process {
            message: message.into(),
            exit_code,
            stderr: stderr.into(),
            signal: None,
        }
    }

    pub fn process_signal(
        message: impl Into<String>,
        exit_code: i32,
        stderr: impl Into<String>,
        signal: impl Into<String>,
    ) -> Self {
        Self::Process {
            message: message.into(),
            exit_code,
            stderr: stderr.into(),
            signal: Some(signal.into()),
        }
    }

    pub fn json_parse(message: impl Into<String>, raw_line: impl Into<String>) -> Self {
        Self::JsonParse {
            message: message.into(),
            raw_line: raw_line.into(),
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
            field: None,
        }
    }

    pub fn validation_field(message: impl Into<String>, field: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
            field: Some(field.into()),
        }
    }

    pub fn timeout(message: impl Into<String>) -> Self {
        Self::Timeout {
            message: message.into(),
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            Self::CliNotFound { .. } => 127,
            Self::Process { exit_code, .. } => *exit_code,
            Self::JsonParse { .. } => 1,
            Self::Validation { .. } => 1,
            Self::Timeout { .. } => 124,
            Self::Cancelled => 130,
            Self::Io(_) => 1,
            Self::SettingsFile(_) => 1,
        }
    }
}

pub type Result<T> = std::result::Result<T, AmpError>;
