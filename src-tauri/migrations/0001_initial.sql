CREATE TABLE IF NOT EXISTS system_prompts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    category TEXT NOT NULL DEFAULT 'عام',
    prompt_body TEXT NOT NULL,
    tone TEXT NOT NULL DEFAULT 'احترافي وودود',
    is_default INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0, 1)),
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS contacts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    jid TEXT NOT NULL UNIQUE,
    phone_e164 TEXT NOT NULL,
    display_name TEXT NOT NULL DEFAULT '',
    is_group INTEGER NOT NULL DEFAULT 0 CHECK (is_group IN (0, 1)),
    filter_mode TEXT NOT NULL DEFAULT 'DEFAULT' CHECK (filter_mode IN ('DEFAULT', 'WHITELIST', 'BLACKLIST')),
    custom_prompt_id INTEGER REFERENCES system_prompts(id) ON DELETE SET NULL,
    last_message_at INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_contacts_filter_last
    ON contacts (filter_mode, is_group, last_message_at DESC);

CREATE INDEX IF NOT EXISTS idx_contacts_phone
    ON contacts (phone_e164);

CREATE TABLE IF NOT EXISTS messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    wa_message_id TEXT NOT NULL UNIQUE,
    contact_id INTEGER NOT NULL REFERENCES contacts(id) ON DELETE CASCADE,
    direction TEXT NOT NULL CHECK (direction IN ('IN', 'OUT')),
    body TEXT NOT NULL,
    batch_id TEXT,
    timestamp INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_messages_contact_time
    ON messages (contact_id, timestamp DESC);

CREATE TABLE IF NOT EXISTS approval_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    short_code TEXT NOT NULL UNIQUE,
    contact_id INTEGER NOT NULL REFERENCES contacts(id) ON DELETE CASCADE,
    prompt_id INTEGER REFERENCES system_prompts(id) ON DELETE SET NULL,
    ai_provider TEXT NOT NULL CHECK (ai_provider IN ('gemini', 'openai', 'deepseek')),
    ai_model TEXT NOT NULL,
    source_message_ids_json TEXT NOT NULL,
    source_preview TEXT NOT NULL,
    summary_text TEXT NOT NULL,
    suggested_reply TEXT NOT NULL,
    final_reply TEXT,
    summary_wa_msg_id TEXT,
    status TEXT NOT NULL DEFAULT 'PENDING'
        CHECK (status IN ('PENDING', 'SENDING', 'SENT', 'REJECTED', 'EXPIRED', 'FAILED')),
    approved_via TEXT CHECK (approved_via IN ('DESKTOP_UI', 'WHATSAPP_CMD')),
    error_message TEXT,
    created_at INTEGER NOT NULL,
    resolved_at INTEGER
);

CREATE INDEX IF NOT EXISTS idx_approvals_status_created
    ON approval_items (status, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_approvals_summary_wa_msg
    ON approval_items (summary_wa_msg_id)
    WHERE summary_wa_msg_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    level TEXT NOT NULL CHECK (level IN ('INFO', 'WARN', 'ERROR')),
    module TEXT NOT NULL,
    message TEXT NOT NULL,
    metadata_json TEXT,
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_audit_logs_level_created
    ON audit_logs (level, created_at DESC);
