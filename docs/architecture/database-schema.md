# تصميم قاعدة البيانات والـ Pagination (SQLite Schema & Query Patterns)

يعتمد التطبيق على **SQLite** عبر مكتبة `sqlx` غير المتزامنة مع ضبط إعدادات الإنتاج فور فتح الاتصال لضمان أعلى سرعة قراءة وكتابة متزامنة بدون قفل (Lock Contention).

---

## 1. إعدادات الاتصال (Connection Pragmas)

```sql
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 5000;
PRAGMA temp_store = MEMORY;
```

---

## 2. مخطط العلاقات (ER Diagram)

```mermaid
erDiagram
    contacts ||--o{ messages : "has"
    contacts ||--o{ approval_items : "triggers"
    system_prompts ||--o{ contacts : "optional override"
    system_prompts ||--o{ approval_items : "generated with"

    contacts {
        INTEGER id PK
        TEXT jid UK
        TEXT phone_e164
        TEXT display_name
        INTEGER is_group
        TEXT filter_mode
        INTEGER custom_prompt_id FK
        INTEGER last_message_at
    }

    messages {
        INTEGER id PK
        TEXT wa_message_id UK
        INTEGER contact_id FK
        TEXT direction
        TEXT body
        TEXT batch_id
        INTEGER timestamp
    }

    approval_items {
        INTEGER id PK
        TEXT short_code UK
        INTEGER contact_id FK
        INTEGER prompt_id FK
        TEXT ai_provider
        TEXT ai_model
        TEXT source_preview
        TEXT summary_text
        TEXT suggested_reply
        TEXT final_reply
        TEXT summary_wa_msg_id
        TEXT status
        TEXT approved_via
        TEXT error_message
        INTEGER created_at
        INTEGER resolved_at
    }

    system_prompts {
        INTEGER id PK
        TEXT title
        TEXT category
        TEXT prompt_body
        TEXT tone
        INTEGER is_default
        INTEGER is_active
        INTEGER updated_at
    }

    app_settings {
        TEXT key PK
        TEXT value
        INTEGER updated_at
    }

    audit_logs {
        INTEGER id PK
        TEXT level
        TEXT module
        TEXT message
        TEXT metadata_json
        INTEGER created_at
    }
```

---

## 3. الـ DDL الكامل مع الفهارس المركبة (`migrations/0001_initial.sql`)

```sql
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

-- فهرس أساسي لسرعة الـ Pagination في شاشة الموافقات
CREATE INDEX IF NOT EXISTS idx_approvals_status_created
    ON approval_items (status, created_at DESC);

-- فهرس سريع لمطابقة الرد القادم من واتساب على رسالة الملخص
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
```

---

## 4. استراتيجية الـ Pagination (خالية من N+1 Queries)

كل شاشة تعرض قوائم كبيرة (**قائمة الموافقات**، **الشاتات المراقبة**، **سجل العمليات**) تعتمد عقد استجابة موحد بين Rust و React:

```ts
export interface PaginatedResponse<T> {
  items: T[];
  page: number;       // 1-indexed
  pageSize: number;   // 10 | 20 | 50 (capped at 100 in Rust)
  totalItems: number;
  totalPages: number;
}
```

### مثال استعلام قائمة الموافقات مع `JOIN` مباشر (Zero N+1)
```sql
SELECT
    a.id, a.short_code, a.summary_text, a.suggested_reply, a.final_reply,
    a.source_preview, a.ai_provider, a.ai_model, a.status, a.approved_via,
    a.created_at, a.resolved_at,
    c.display_name AS contact_name,
    c.phone_e164 AS contact_phone
FROM approval_items a
INNER JOIN contacts c ON c.id = a.contact_id
WHERE (?1 IS NULL OR a.status = ?1)
  AND (?2 IS NULL OR c.display_name LIKE '%' || ?2 || '%' OR c.phone_e164 LIKE '%' || ?2 || '%' OR a.short_code LIKE '%' || ?2 || '%')
ORDER BY a.created_at DESC
LIMIT ?3 OFFSET ?4;
```

### القفل الذري لمنع الازدواجية (Atomic Approval Lock)
```sql
UPDATE approval_items
SET status = 'SENDING',
    final_reply = COALESCE(?2, suggested_reply),
    approved_via = ?3
WHERE id = ?1 AND status = 'PENDING';
-- إذا كان rows_affected == 0 فهذا يعني أن الطلب تمت معالجته بالفعل من جهاز آخر.
```
