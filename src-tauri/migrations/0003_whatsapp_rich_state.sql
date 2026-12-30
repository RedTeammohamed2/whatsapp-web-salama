-- Adds WhatsApp-native profile metadata (avatar, about/bio, presence, unread)
-- and message receipts/replies/media types to Salama WA.

ALTER TABLE contacts ADD COLUMN avatar_url TEXT NOT NULL DEFAULT '';
ALTER TABLE contacts ADD COLUMN about_text TEXT NOT NULL DEFAULT '';
ALTER TABLE contacts ADD COLUMN unread_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE contacts ADD COLUMN last_seen_at INTEGER NOT NULL DEFAULT 0;
ALTER TABLE contacts ADD COLUMN is_online INTEGER NOT NULL DEFAULT 0;

ALTER TABLE messages ADD COLUMN receipt_status TEXT NOT NULL DEFAULT 'SENT';
ALTER TABLE messages ADD COLUMN quoted_msg_id TEXT;
ALTER TABLE messages ADD COLUMN media_type TEXT NOT NULL DEFAULT 'text';

CREATE INDEX IF NOT EXISTS idx_messages_wa_id
    ON messages (wa_message_id);
