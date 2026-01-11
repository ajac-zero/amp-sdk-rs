use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextContent {
    #[serde(rename = "type")]
    pub content_type: TextContentType,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextContentType {
    Text,
}

impl Default for TextContentType {
    fn default() -> Self {
        Self::Text
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolUseContent {
    #[serde(rename = "type")]
    pub content_type: ToolUseContentType,
    pub id: String,
    pub name: String,
    pub input: serde_json::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolUseContentType {
    ToolUse,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResultContent {
    #[serde(rename = "type")]
    pub content_type: ToolResultContentType,
    pub tool_use_id: String,
    pub content: String,
    #[serde(default)]
    pub is_error: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolResultContentType {
    ToolResult,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_creation_input_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: u64,
    #[serde(default)]
    pub service_tier: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum McpServerConnectionStatus {
    Connected,
    Connecting,
    ConnectionFailed,
    Disabled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerStatus {
    pub name: String,
    pub status: McpServerConnectionStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AssistantContent {
    Text(TextContent),
    ToolUse(ToolUseContent),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    EndTurn,
    ToolUse,
    MaxTokens,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantMessageDetails {
    pub id: Option<String>,
    #[serde(rename = "type")]
    pub message_type: Option<String>,
    pub role: String,
    pub model: Option<String>,
    pub content: Vec<AssistantContent>,
    pub stop_reason: Option<StopReason>,
    pub stop_sequence: Option<String>,
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UserContent {
    Text(TextContent),
    ToolResult(ToolResultContent),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserMessageDetails {
    pub role: String,
    pub content: Vec<UserContent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMessage {
    #[serde(rename = "type")]
    pub message_type: String,
    pub session_id: String,
    pub subtype: String,
    pub cwd: String,
    pub tools: Vec<String>,
    pub mcp_servers: Vec<McpServerStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantMessage {
    #[serde(rename = "type")]
    pub message_type: String,
    pub session_id: String,
    pub message: AssistantMessageDetails,
    pub parent_tool_use_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserMessage {
    #[serde(rename = "type")]
    pub message_type: String,
    pub session_id: String,
    pub message: UserMessageDetails,
    pub parent_tool_use_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultMessage {
    #[serde(rename = "type")]
    pub message_type: String,
    pub session_id: String,
    pub subtype: String,
    pub is_error: bool,
    pub result: Option<String>,
    pub error: Option<String>,
    pub duration_ms: u64,
    pub num_turns: u32,
    pub usage: Option<Usage>,
    pub permission_denials: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum StreamMessage {
    #[serde(rename = "system")]
    System(SystemMessagePayload),
    #[serde(rename = "assistant")]
    Assistant(AssistantMessagePayload),
    #[serde(rename = "user")]
    User(UserMessagePayload),
    #[serde(rename = "result")]
    Result(ResultMessagePayload),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMessagePayload {
    pub session_id: String,
    pub subtype: String,
    pub cwd: String,
    pub tools: Vec<String>,
    pub mcp_servers: Vec<McpServerStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantMessagePayload {
    pub session_id: String,
    pub message: AssistantMessageDetails,
    pub parent_tool_use_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserMessagePayload {
    pub session_id: String,
    pub message: UserMessageDetails,
    pub parent_tool_use_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultMessagePayload {
    pub session_id: String,
    pub subtype: String,
    pub is_error: bool,
    #[serde(default)]
    pub result: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    pub duration_ms: u64,
    pub num_turns: u32,
    pub usage: Option<Usage>,
    pub permission_denials: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInputMessageDetails {
    #[serde(default = "default_user_role")]
    pub role: String,
    #[serde(default)]
    pub content: Vec<UserContent>,
}

fn default_user_role() -> String {
    "user".to_string()
}

impl Default for UserInputMessageDetails {
    fn default() -> Self {
        Self {
            role: default_user_role(),
            content: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInputMessage {
    #[serde(rename = "type", default = "default_user_type")]
    pub message_type: String,
    #[serde(default)]
    pub message: UserInputMessageDetails,
}

fn default_user_type() -> String {
    "user".to_string()
}

impl Default for UserInputMessage {
    fn default() -> Self {
        Self {
            message_type: default_user_type(),
            message: UserInputMessageDetails::default(),
        }
    }
}

impl UserInputMessage {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            message_type: "user".to_string(),
            message: UserInputMessageDetails {
                role: "user".to_string(),
                content: vec![UserContent::Text(TextContent {
                    content_type: TextContentType::Text,
                    text: text.into(),
                })],
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionAction {
    Allow,
    Reject,
    Ask,
    Delegate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionContext {
    Thread,
    Subagent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    pub tool: String,
    pub action: PermissionAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matches: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<PermissionContext>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

impl Permission {
    pub fn new(tool: impl Into<String>, action: PermissionAction) -> Self {
        Self {
            tool: tool.into(),
            action,
            matches: None,
            context: None,
            to: None,
        }
    }

    pub fn with_matches(mut self, matches: serde_json::Value) -> Self {
        self.matches = Some(matches);
        self
    }

    pub fn with_context(mut self, context: PermissionContext) -> Self {
        self.context = Some(context);
        self
    }

    pub fn delegate(tool: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            tool: tool.into(),
            action: PermissionAction::Delegate,
            matches: None,
            context: None,
            to: Some(to.into()),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct McpServer {
    pub command: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub env: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct McpConfig {
    #[serde(flatten)]
    pub servers: HashMap<String, McpServer>,
}

impl McpConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_server(mut self, name: impl Into<String>, server: McpServer) -> Self {
        self.servers.insert(name.into(), server);
        self
    }

    pub fn to_json_string(&self) -> serde_json::Result<String> {
        serde_json::to_string(&self.servers)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Private,
    Public,
    Workspace,
    Group,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
    Audit,
}

#[derive(Debug, Clone)]
pub enum ContinueThread {
    Latest,
    ThreadId(String),
}

#[derive(Debug, Clone, Default)]
pub struct AmpOptions {
    pub cwd: Option<String>,
    pub dangerously_allow_all: bool,
    pub visibility: Option<Visibility>,
    pub settings_file: Option<String>,
    pub log_level: Option<LogLevel>,
    pub log_file: Option<String>,
    pub env: HashMap<String, String>,
    pub continue_thread: Option<ContinueThread>,
    pub mcp_config: Option<McpConfig>,
    pub toolbox: Option<String>,
    pub permissions: Option<Vec<Permission>>,
}

impl AmpOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cwd(mut self, cwd: impl Into<String>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    pub fn dangerously_allow_all(mut self) -> Self {
        self.dangerously_allow_all = true;
        self
    }

    pub fn visibility(mut self, visibility: Visibility) -> Self {
        self.visibility = Some(visibility);
        self
    }

    pub fn settings_file(mut self, path: impl Into<String>) -> Self {
        self.settings_file = Some(path.into());
        self
    }

    pub fn log_level(mut self, level: LogLevel) -> Self {
        self.log_level = Some(level);
        self
    }

    pub fn log_file(mut self, path: impl Into<String>) -> Self {
        self.log_file = Some(path.into());
        self
    }

    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.insert(key.into(), value.into());
        self
    }

    pub fn continue_latest(mut self) -> Self {
        self.continue_thread = Some(ContinueThread::Latest);
        self
    }

    pub fn continue_thread(mut self, thread_id: impl Into<String>) -> Self {
        self.continue_thread = Some(ContinueThread::ThreadId(thread_id.into()));
        self
    }

    pub fn mcp_config(mut self, config: McpConfig) -> Self {
        self.mcp_config = Some(config);
        self
    }

    pub fn toolbox(mut self, path: impl Into<String>) -> Self {
        self.toolbox = Some(path.into());
        self
    }

    pub fn permission(mut self, permission: Permission) -> Self {
        self.permissions.get_or_insert_with(Vec::new).push(permission);
        self
    }

    pub fn permissions(mut self, permissions: Vec<Permission>) -> Self {
        self.permissions = Some(permissions);
        self
    }
}
