//! Amp Rust SDK
//!
//! This SDK provides a Rust interface to the Amp CLI, allowing you to
//! run Amp programmatically in Rust applications. It wraps the Amp CLI
//! with the --stream-json flag to provide structured output.
//!
//! # Example
//!
//! ```no_run
//! use amp_sdk::{execute, AmpOptions, StreamMessage};
//! use futures::StreamExt;
//!
//! #[tokio::main]
//! async fn main() {
//!     let options = AmpOptions::builder().dangerously_allow_all(true).build();
//!
//!     let mut stream = std::pin::pin!(execute("What is 2 + 2?", Some(options)));
//!
//!     while let Some(result) = stream.next().await {
//!         match result {
//!             Ok(StreamMessage::Assistant(msg)) => {
//!                 println!("Assistant: {:?}", msg.message.content);
//!             }
//!             Ok(StreamMessage::Result(msg)) => {
//!                 println!("Done in {}ms", msg.duration_ms);
//!             }
//!             Ok(_) => {}
//!             Err(e) => eprintln!("Error: {}", e),
//!         }
//!     }
//! }
//! ```

mod cli;
mod error;
mod execute;
mod types;

pub use cli::{create_permission, create_user_message, find_amp_cli};
pub use error::{AmpError, Result};
pub use execute::{execute, execute_streaming};
pub use types::{
    AmpOptions,
    AssistantContent,
    AssistantMessage,
    AssistantMessageDetails,
    AssistantMessagePayload,
    ContinueThread,
    LogLevel,
    McpConfig,
    McpServer,
    McpServerConnectionStatus,
    McpServerStatus,
    Permission,
    PermissionAction,
    PermissionContext,
    ResultMessage,
    ResultMessagePayload,
    StopReason,
    StreamMessage,
    SystemMessage,
    SystemMessagePayload,
    TextContent,
    TextContentType,
    ToolResultContent,
    ToolResultContentType,
    ToolUseContent,
    ToolUseContentType,
    Usage,
    UserContent,
    UserInputMessage,
    UserInputMessageDetails,
    UserMessage,
    UserMessageDetails,
    UserMessagePayload,
    Visibility,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
