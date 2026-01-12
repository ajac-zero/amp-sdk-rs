# Amp Rust SDK

Use the Amp SDK to programmatically deploy the Amp agent anywhere you run Rust. Execute Amp CLI commands programmatically with full type safety, streaming responses, and complete control over your AI coding agent workflows.

## Why use the Amp SDK?

The Amp Rust SDK brings the Amp agent directly into your applications with simple, reliable functionality:

- **Stream Inputs**: Send prompts and messages incrementally to the Amp agent
- **Stream Outputs**: Receive structured JSON responses (system, assistant, result) as the agent executes tasks
- **Multi-turn Conversations**: Maintain back-and-forth interactions across multiple executions
- **Thread Continuity**: Continue an existing thread (latest or by ID) to build stateful agent workflows
- **Programmatic Settings**: Configure working directories, settings, and tools without user prompts — ideal for automation
- **MCP Integration**: Extend Amp with custom Model Context Protocol servers and tools
- **Custom Tools**: Define and use custom tools to extend Amp's functionality with Toolboxes

## What can you build?

The Amp SDK enables a wide range of AI-powered applications:

### Development Tools

- **Code Review Agent**: Automated pull request analysis and feedback
- **Documentation Generator**: Create and maintain project documentation
- **Test Automation**: Generate and execute test suites
- **Migration Assistant**: Help upgrade codebases and refactor legacy code

### Workflow Automation

- **CI/CD Integration**: Smart build and deployment pipelines
- **Issue Triage**: Automatically categorize and prioritize bug reports
- **Code Quality Monitoring**: Continuous analysis of code health metrics
- **Release Management**: Automated changelog generation and version bumping

## Quick Start

### Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
amp-sdk = "0.1"
```

Once installed, add your API key to the environment. You can access your API key at [ampcode.com/settings](https://ampcode.com/settings).

If you already have the Amp CLI installed locally, you can log in using the following command `amp login`.

### Your First Amp Command

Now that you have the SDK installed and your API key set up, you can start using Amp with the `execute()` function:

```rust
use amp_sdk::{execute, AmpOptions, StreamMessage};
use futures::StreamExt;

#[tokio::main]
async fn main() {
    let options = AmpOptions::builder()
        .dangerously_allow_all(true)
        .build();

    let mut stream = std::pin::pin!(execute("What is 2 + 2?", Some(options)));

    while let Some(result) = stream.next().await {
        match result {
            Ok(StreamMessage::Assistant(msg)) => {
                println!("Assistant: {:?}", msg.message.content);
            }
            Ok(StreamMessage::Result(msg)) => {
                println!("Done in {}ms", msg.duration_ms);
            }
            Ok(_) => {}
            Err(e) => eprintln!("Error: {}", e),
        }
    }
}
```

The `execute()` function only requires that you provide a `prompt` to get started. The SDK streams messages as the agent works, letting you handle responses and integrate them directly into your application.

## Core Concepts

### Message Streaming

The SDK streams different types of messages as your agent executes:

```rust
use amp_sdk::{execute, AmpOptions, AssistantContent, StreamMessage};
use futures::StreamExt;

#[tokio::main]
async fn main() {
    let options = AmpOptions::builder()
        .dangerously_allow_all(true)
        .build();

    let mut stream = std::pin::pin!(execute("Explain async in Rust", Some(options)));

    while let Some(result) = stream.next().await {
        match result {
            Ok(StreamMessage::System(msg)) => {
                eprintln!("[system] Session started: {}", msg.session_id);
            }
            Ok(StreamMessage::Assistant(msg)) => {
                for content in &msg.message.content {
                    match content {
                        AssistantContent::Text(text) => {
                            print!("{}", text.text);
                        }
                        AssistantContent::ToolUse(tool) => {
                            eprintln!("\n[tool] Using: {}", tool.name);
                        }
                    }
                }
            }
            Ok(StreamMessage::Result(msg)) => {
                eprintln!("[result] Completed in {}ms", msg.duration_ms);
            }
            _ => {}
        }
    }
}
```

### Thread Continuity

Continue conversations across multiple interactions:

```rust
use amp_sdk::{execute, AmpOptions, ContinueThread};

let options = AmpOptions::builder()
    .continue_thread(ContinueThread::Latest)
    .dangerously_allow_all(true)
    .build();

// Or continue a specific thread by ID
let options = AmpOptions::builder()
    .continue_thread(ContinueThread::Id("T-abc123".to_string()))
    .dangerously_allow_all(true)
    .build();
```

## Common Configuration

### Skip Permission Prompts

For automation scenarios, bypass permission prompts:

```rust
let options = AmpOptions::builder()
    .dangerously_allow_all(true)
    .build();
```

### Working Directory

Specify where Amp should run:

```rust
let options = AmpOptions::builder()
    .cwd("/path/to/project")
    .build();
```

### Enable Debug Logging

See what's happening under the hood:

```rust
use amp_sdk::{AmpOptions, LogLevel};

let options = AmpOptions::builder()
    .log_level(LogLevel::Debug)
    .build();
```

### Tool Permissions

Control which tools Amp can use with fine-grained permissions:

```rust
use amp_sdk::{AmpOptions, Permission, PermissionAction};

let options = AmpOptions::builder()
    .permissions(vec![
        Permission::builder()
            .tool("Bash".to_string())
            .action(PermissionAction::Allow)
            .build(),
    ])
    .build();
```

## Types

### AmpOptions

Configuration options for the `execute()` function.

| Property | Type | Default | Description |
|----------|------|---------|-------------|
| `cwd` | `Option<String>` | `None` | Working directory for Amp execution |
| `dangerously_allow_all` | `bool` | `false` | Allow all tool usage without permission prompts |
| `visibility` | `Option<Visibility>` | `None` | Thread visibility level |
| `settings_file` | `Option<String>` | `None` | Path to settings file |
| `log_level` | `Option<LogLevel>` | `None` | Logging verbosity |
| `log_file` | `Option<String>` | `None` | Path to log file |
| `continue_thread` | `Option<ContinueThread>` | `None` | Thread continuation mode |
| `mcp_config` | `Option<McpConfig>` | `None` | MCP server configuration |
| `env` | `Option<HashMap<String, String>>` | `None` | Additional environment variables |
| `toolbox` | `Option<String>` | `None` | Path to toolbox directory |
| `permissions` | `Option<Vec<Permission>>` | `None` | Tool permission rules |

### Message Types

The SDK streams various message types during execution:

- **`StreamMessage::System`**: Initial message containing session information and available tools
- **`StreamMessage::Assistant`**: AI assistant responses with text content and tool usage
- **`StreamMessage::User`**: User input messages
- **`StreamMessage::Result`**: Final execution result with timing and turn count

## Requirements

- Rust 2024 edition or later
- The Amp CLI must be installed (`npm install -g @sourcegraph/amp`)

## License

MIT
