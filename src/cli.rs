use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::Deserialize;
use tempfile::TempDir;
use tokio::process::Command;

use crate::error::{AmpError, Result};
use crate::types::{AmpOptions, ContinueThread, LogLevel, Permission, Visibility};

#[derive(Deserialize)]
struct PackageJson {
    bin: Option<HashMap<String, String>>,
}

pub fn find_amp_cli() -> Result<Vec<String>> {
    if let Ok(cli_path) = std::env::var("AMP_CLI_PATH") {
        if Path::new(&cli_path).is_file() {
            return Ok(vec!["node".to_string(), cli_path]);
        }
    }

    if let Some(cli_path) = try_resolve_via_node() {
        return Ok(vec!["node".to_string(), cli_path]);
    }

    if which::which("amp").is_ok() {
        return Ok(vec!["amp".to_string()]);
    }

    Err(AmpError::cli_not_found(
        "Amp CLI not found. Please install it with: npm install -g @sourcegraph/amp",
    ))
}

fn try_resolve_via_node() -> Option<String> {
    let output = std::process::Command::new("node")
        .args(["-p", "require.resolve('@sourcegraph/amp/package.json')"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let package_json_path = String::from_utf8(output.stdout).ok()?.trim().to_string();
    let package_dir = Path::new(&package_json_path).parent()?;

    let package_content = std::fs::read_to_string(&package_json_path).ok()?;
    let package_data: PackageJson = serde_json::from_str(&package_content).ok()?;

    let bin_path = package_data.bin?.get("amp")?.clone();
    let full_bin_path = package_dir.join(&bin_path);

    if full_bin_path.is_file() {
        full_bin_path.to_str().map(String::from)
    } else {
        None
    }
}

pub struct SettingsFile {
    pub path: PathBuf,
    pub _temp_dir: TempDir,
}

pub async fn build_settings_file(
    options: &AmpOptions,
) -> Result<Option<SettingsFile>> {
    let permissions = match &options.permissions {
        Some(p) if !p.is_empty() => p,
        _ => return Ok(None),
    };

    let mut merged_settings: serde_json::Value = if let Some(ref settings_path) = options.settings_file {
        let path = std::fs::canonicalize(settings_path).map_err(|e| {
            AmpError::SettingsFile(format!(
                "Settings file not found or not accessible: {}: {}",
                settings_path, e
            ))
        })?;

        let content = tokio::fs::read_to_string(&path).await.map_err(|e| {
            AmpError::SettingsFile(format!("Failed to read settings file {}: {}", settings_path, e))
        })?;

        serde_json::from_str(&content).map_err(|e| {
            AmpError::SettingsFile(format!("Invalid JSON in settings file {}: {}", settings_path, e))
        })?
    } else {
        serde_json::json!({})
    };

    let permissions_json: Vec<serde_json::Value> = permissions
        .iter()
        .map(|p| serde_json::to_value(p))
        .collect::<std::result::Result<_, _>>()
        .map_err(|e| AmpError::SettingsFile(format!("Failed to serialize permissions: {}", e)))?;

    merged_settings["amp.permissions"] = serde_json::Value::Array(permissions_json);

    let temp_dir = TempDir::new().map_err(|e| {
        AmpError::SettingsFile(format!("Failed to create temp directory: {}", e))
    })?;

    let temp_settings_path = temp_dir.path().join("settings.json");
    let content = serde_json::to_string_pretty(&merged_settings).map_err(|e| {
        AmpError::SettingsFile(format!("Failed to serialize settings: {}", e))
    })?;

    tokio::fs::write(&temp_settings_path, &content).await.map_err(|e| {
        AmpError::SettingsFile(format!("Failed to write settings file: {}", e))
    })?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o600);
        std::fs::set_permissions(&temp_settings_path, perms).map_err(|e| {
            AmpError::SettingsFile(format!("Failed to set permissions on settings file: {}", e))
        })?;
    }

    Ok(Some(SettingsFile {
        path: temp_settings_path,
        _temp_dir: temp_dir,
    }))
}

pub fn build_environment_variables(options: &AmpOptions) -> HashMap<String, String> {
    let mut env: HashMap<String, String> = options
        .env
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    for (key, value) in std::env::vars() {
        env.insert(key, value);
    }

    if let Some(ref toolbox) = options.toolbox {
        env.insert("AMP_TOOLBOX".to_string(), toolbox.clone());
    }

    let sdk_version =
        std::env::var("AMP_SDK_VERSION").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string());
    env.insert("AMP_SDK_VERSION".to_string(), sdk_version);

    env
}

pub fn build_cli_args(options: &AmpOptions, settings_file_override: Option<&Path>) -> Vec<String> {
    let mut args = Vec::new();

    match &options.continue_thread {
        Some(ContinueThread::Latest) => {
            args.extend(["threads".to_string(), "continue".to_string()]);
        }
        Some(ContinueThread::ThreadId(id)) => {
            args.extend([
                "threads".to_string(),
                "continue".to_string(),
                id.clone(),
            ]);
        }
        None => {}
    }

    args.extend(["--execute".to_string(), "--stream-json".to_string()]);

    if options.dangerously_allow_all {
        args.push("--dangerously-allow-all".to_string());
    }

    if let Some(visibility) = &options.visibility {
        let vis_str = match visibility {
            Visibility::Private => "private",
            Visibility::Public => "public",
            Visibility::Workspace => "workspace",
            Visibility::Group => "group",
        };
        args.extend(["--visibility".to_string(), vis_str.to_string()]);
    }

    let settings_path = settings_file_override
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| options.settings_file.clone());

    if let Some(path) = settings_path {
        args.extend(["--settings-file".to_string(), path]);
    }

    if let Some(level) = &options.log_level {
        let level_str = match level {
            LogLevel::Debug => "debug",
            LogLevel::Info => "info",
            LogLevel::Warn => "warn",
            LogLevel::Error => "error",
            LogLevel::Audit => "audit",
        };
        args.extend(["--log-level".to_string(), level_str.to_string()]);
    }

    if let Some(path) = &options.log_file {
        args.extend(["--log-file".to_string(), path.clone()]);
    }

    if let Some(mcp_config) = &options.mcp_config {
        if let Ok(config_str) = mcp_config.to_json_string() {
            args.extend(["--mcp-config".to_string(), config_str]);
        }
    }

    args
}

pub fn build_command(
    cli_cmd: &[String],
    args: &[String],
    env: &HashMap<String, String>,
    cwd: Option<&str>,
    streaming_input: bool,
) -> Command {
    let mut full_args: Vec<&str> = cli_cmd.iter().skip(1).map(|s| s.as_str()).collect();
    full_args.extend(args.iter().map(|s| s.as_str()));

    if streaming_input {
        full_args.push("--stream-json-input");
    }

    let mut cmd = Command::new(&cli_cmd[0]);
    cmd.args(&full_args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .envs(env);

    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }

    cmd
}

pub fn create_permission(tool: impl Into<String>, action: crate::types::PermissionAction) -> Permission {
    Permission::new(tool, action)
}

pub fn create_user_message(text: impl Into<String>) -> crate::types::UserInputMessage {
    crate::types::UserInputMessage::new(text)
}
