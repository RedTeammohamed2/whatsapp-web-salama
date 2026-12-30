use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FilterMode {
    Default,
    Whitelist,
    Blacklist,
}

impl FilterMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            FilterMode::Default => "DEFAULT",
            FilterMode::Whitelist => "WHITELIST",
            FilterMode::Blacklist => "BLACKLIST",
        }
    }
}

impl FromStr for FilterMode {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "DEFAULT" => Ok(FilterMode::Default),
            "WHITELIST" => Ok(FilterMode::Whitelist),
            "BLACKLIST" => Ok(FilterMode::Blacklist),
            other => Err(format!("invalid filter mode: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AiProviderKind {
    Gemini,
    Openai,
    Deepseek,
}

impl AiProviderKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            AiProviderKind::Gemini => "gemini",
            AiProviderKind::Openai => "openai",
            AiProviderKind::Deepseek => "deepseek",
        }
    }

    pub fn keyring_account(&self) -> &'static str {
        match self {
            AiProviderKind::Gemini => "ai_key_gemini",
            AiProviderKind::Openai => "ai_key_openai",
            AiProviderKind::Deepseek => "ai_key_deepseek",
        }
    }
}

impl FromStr for AiProviderKind {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "gemini" => Ok(AiProviderKind::Gemini),
            "openai" | "chatgpt" => Ok(AiProviderKind::Openai),
            "deepseek" => Ok(AiProviderKind::Deepseek),
            other => Err(format!("unsupported AI provider: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApprovalStatus {
    Pending,
    Sending,
    Sent,
    Rejected,
    Expired,
    Failed,
}

impl ApprovalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ApprovalStatus::Pending => "PENDING",
            ApprovalStatus::Sending => "SENDING",
            ApprovalStatus::Sent => "SENT",
            ApprovalStatus::Rejected => "REJECTED",
            ApprovalStatus::Expired => "EXPIRED",
            ApprovalStatus::Failed => "FAILED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApprovedVia {
    DesktopUi,
    WhatsappCmd,
}

impl ApprovedVia {
    pub fn as_str(&self) -> &'static str {
        match self {
            ApprovedVia::DesktopUi => "DESKTOP_UI",
            ApprovedVia::WhatsappCmd => "WHATSAPP_CMD",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    pub id: i64,
    pub jid: String,
    pub phone_e164: String,
    pub display_name: String,
    pub avatar_url: String,
    pub about_text: String,
    pub is_group: bool,
    pub filter_mode: String,
    pub custom_prompt_id: Option<i64>,
    pub unread_count: i64,
    pub last_seen_at: i64,
    pub is_online: bool,
    pub last_message_at: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ContactSummary {
    pub id: i64,
    pub jid: String,
    pub phone_e164: String,
    pub display_name: String,
    pub avatar_url: String,
    pub about_text: String,
    pub is_group: bool,
    pub filter_mode: String,
    pub custom_prompt_id: Option<i64>,
    pub unread_count: i64,
    pub last_seen_at: i64,
    pub is_online: bool,
    pub last_message_at: i64,
    pub last_message_preview: String,
    pub last_message_direction: String,
    pub last_message_receipt: String,
    pub pending_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: i64,
    pub wa_message_id: String,
    pub contact_id: i64,
    pub direction: String,
    pub body: String,
    pub media_type: String,
    pub quoted_msg_id: Option<String>,
    pub receipt_status: String,
    pub batch_id: Option<String>,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ApprovalItemView {
    pub id: i64,
    pub short_code: String,
    pub contact_id: i64,
    pub contact_name: String,
    pub contact_phone: String,
    pub prompt_id: Option<i64>,
    pub ai_provider: String,
    pub ai_model: String,
    pub source_preview: String,
    pub summary_text: String,
    pub suggested_reply: String,
    pub final_reply: Option<String>,
    pub summary_wa_msg_id: Option<String>,
    pub status: String,
    pub approved_via: Option<String>,
    pub error_message: Option<String>,
    pub created_at: i64,
    pub resolved_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ApprovalTargetInfo {
    pub id: i64,
    pub short_code: String,
    pub contact_id: i64,
    pub contact_jid: String,
    pub contact_name: String,
    pub contact_phone: String,
    pub source_preview: String,
    pub summary_text: String,
    pub suggested_reply: String,
    pub final_reply: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SystemPrompt {
    pub id: i64,
    pub title: String,
    pub category: String,
    pub prompt_body: String,
    pub tone: String,
    pub is_default: bool,
    pub is_active: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavePromptRequest {
    pub id: Option<i64>,
    pub title: String,
    pub category: String,
    pub prompt_body: String,
    pub tone: String,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub ai_provider: String,
    pub gemini_model: String,
    pub openai_model: String,
    pub deepseek_model: String,
    pub target_summary_phone: String,
    pub debounce_window_secs: u64,
    pub ignore_groups: bool,
    pub filter_policy: String,
    pub confirm_before_send: bool,
    pub theme: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            ai_provider: "gemini".to_string(),
            gemini_model: "gemini-2.5-flash".to_string(),
            openai_model: "gpt-4o-mini".to_string(),
            deepseek_model: "deepseek-chat".to_string(),
            target_summary_phone: String::new(),
            debounce_window_secs: 12,
            ignore_groups: true,
            filter_policy: "default_allow".to_string(),
            confirm_before_send: true,
            theme: "dark".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyStatus {
    pub provider: String,
    pub configured: bool,
    pub masked_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaConnectionStatus {
    pub state: String,
    pub self_jid: Option<String>,
    pub push_name: Option<String>,
    pub qr_data: Option<String>,
    pub last_error: Option<String>,
}

impl Default for WaConnectionStatus {
    fn default() -> Self {
        Self {
            state: "disconnected".to_string(),
            self_jid: None,
            push_name: None,
            qr_data: None,
            last_error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogEntry {
    pub id: i64,
    pub level: String,
    pub module: String,
    pub message: String,
    pub metadata_json: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptTestResult {
    pub summary_text: String,
    pub suggested_reply: String,
    pub intent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaSyncStatus {
    pub state: String,
    pub synced_chats: i64,
    pub synced_messages: i64,
    pub last_synced_at: Option<i64>,
}

impl Default for WaSyncStatus {
    fn default() -> Self {
        Self {
            state: "idle".to_string(),
            synced_chats: 0,
            synced_messages: 0,
            last_synced_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemNotice {
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatTypingEvent {
    pub contact_id: i64,
    pub jid: String,
    pub state: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactPresenceEvent {
    pub contact_id: i64,
    pub is_online: bool,
    pub last_seen_at: i64,
}
