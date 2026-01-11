use std::pin::Pin;

use async_stream::try_stream;
use futures::stream::Stream;
use futures::StreamExt;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Child;

use crate::cli::{
    build_cli_args, build_command, build_environment_variables, build_settings_file, find_amp_cli,
};
use crate::error::{AmpError, Result};
use crate::types::{AmpOptions, StreamMessage, UserInputMessage};

fn parse_stream_message(line: &str) -> Result<StreamMessage> {
    serde_json::from_str(line).map_err(|e| AmpError::json_parse(e.to_string(), line.to_string()))
}

async fn handle_process_exit(child: &mut Child) -> Result<()> {
    let status = child.wait().await?;

    if status.success() {
        return Ok(());
    }

    let exit_code = status.code().unwrap_or(1);

    let stderr = if let Some(ref mut stderr) = child.stderr {
        let mut buf = String::new();
        let mut reader = BufReader::new(stderr);
        let _ = reader.read_line(&mut buf).await;
        buf
    } else {
        String::new()
    };

    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            let sig_name = match signal {
                2 => "SIGINT",
                9 => "SIGKILL",
                15 => "SIGTERM",
                _ => "UNKNOWN",
            };
            return Err(AmpError::process_signal(
                format!("Process killed by signal {}", sig_name),
                -signal,
                stderr,
                sig_name,
            ));
        }
    }

    Err(AmpError::process(
        format!("Process exited with code {}", exit_code),
        exit_code,
        stderr,
    ))
}

pub fn execute(
    prompt: &str,
    options: Option<AmpOptions>,
) -> impl Stream<Item = Result<StreamMessage>> + '_ {
    execute_internal(prompt.to_string(), options, None)
}

pub fn execute_streaming<S>(
    input_stream: S,
    options: Option<AmpOptions>,
) -> impl Stream<Item = Result<StreamMessage>>
where
    S: Stream<Item = UserInputMessage> + Send + 'static,
{
    execute_internal(String::new(), options, Some(Box::pin(input_stream)))
}

fn execute_internal(
    initial_prompt: String,
    options: Option<AmpOptions>,
    input_stream: Option<Pin<Box<dyn Stream<Item = UserInputMessage> + Send>>>,
) -> impl Stream<Item = Result<StreamMessage>> {
    try_stream! {
        let amp_options = options.unwrap_or_default();
        let cli_cmd = find_amp_cli()?;
        let settings_file = build_settings_file(&amp_options).await?;

        let settings_path = settings_file.as_ref().map(|sf| sf.path.as_path());
        let args = build_cli_args(&amp_options, settings_path);
        let env = build_environment_variables(&amp_options);
        let cwd = amp_options.cwd.as_deref().or_else(|| {
            std::env::current_dir().ok().and_then(|p| p.to_str().map(String::from)).as_deref().map(|_| ".")
        });

        let is_streaming = input_stream.is_some();

        let debug_enabled = std::env::var("AMP_DEBUG").is_ok()
            || amp_options.log_level == Some(crate::types::LogLevel::Debug);

        if debug_enabled {
            let full_cmd: Vec<_> = cli_cmd.iter().chain(args.iter()).collect();
            eprintln!("[DEBUG] Executing: {}", full_cmd.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" "));
            if let Some(dir) = cwd {
                eprintln!("[DEBUG] Working directory: {}", dir);
            }
        }

        let mut cmd = build_command(&cli_cmd, &args, &env, cwd, is_streaming);
        let mut child = cmd.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                AmpError::cli_not_found(format!("Failed to start CLI: {}", e))
            } else {
                AmpError::Io(e)
            }
        })?;

        let mut stdin = child.stdin.take().expect("stdin should be available");
        let stdout = child.stdout.take().expect("stdout should be available");

        let input_handle = tokio::spawn(async move {
            if let Some(mut stream) = input_stream {
                while let Some(msg) = stream.next().await {
                    let json = match serde_json::to_string(&msg) {
                        Ok(j) => j,
                        Err(_) => continue,
                    };
                    if stdin.write_all(json.as_bytes()).await.is_err() {
                        break;
                    }
                    if stdin.write_all(b"\n").await.is_err() {
                        break;
                    }
                    if stdin.flush().await.is_err() {
                        break;
                    }
                }
            } else if !initial_prompt.is_empty() {
                let _ = stdin.write_all(initial_prompt.as_bytes()).await;
                let _ = stdin.write_all(b"\n").await;
                let _ = stdin.flush().await;
            }
            drop(stdin);
        });

        let mut reader = BufReader::new(stdout).lines();

        while let Some(line) = reader.next_line().await? {
            if line.trim().is_empty() {
                continue;
            }
            let message = parse_stream_message(&line)?;
            yield message;
        }

        input_handle.await.ok();
        handle_process_exit(&mut child).await?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_system_message() {
        let json = r#"{"type":"system","session_id":"test-123","subtype":"init","cwd":"/tmp","tools":["Read","Bash"],"mcp_servers":[]}"#;
        let msg = parse_stream_message(json).unwrap();
        assert!(matches!(msg, StreamMessage::System(_)));
    }

    #[test]
    fn test_parse_result_message() {
        let json = r#"{"type":"result","session_id":"test-123","subtype":"success","is_error":false,"result":"done","duration_ms":100,"num_turns":1}"#;
        let msg = parse_stream_message(json).unwrap();
        assert!(matches!(msg, StreamMessage::Result(_)));
    }
}
