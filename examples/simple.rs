use amp_sdk::{execute, AmpOptions, AssistantContent, StreamMessage};
use futures::StreamExt;

#[tokio::main]
async fn main() {
    let prompt = std::env::args().nth(1).unwrap_or_else(|| "What is 2 + 2?".to_string());

    let options = AmpOptions::builder().dangerously_allow_all(true).build();

    let mut stream = std::pin::pin!(execute(&prompt, Some(options)));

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
            Ok(StreamMessage::User(_)) => {}
            Ok(StreamMessage::Result(msg)) => {
                println!();
                eprintln!(
                    "[result] Completed in {}ms ({} turns)",
                    msg.duration_ms, msg.num_turns
                );
            }
            Err(e) => {
                eprintln!("[error] {}", e);
                std::process::exit(1);
            }
        }
    }
}
