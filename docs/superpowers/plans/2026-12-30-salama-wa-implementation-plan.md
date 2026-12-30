# Salama WA Implementation Plan

> **For agentic workers:** Execute tasks inline step-by-step directly in this session (per user instruction: do NOT spawn subagents). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build **Salama WA**, a lightweight Windows 11 desktop WhatsApp automation app (Tauri v2 + Rust + React + SQLite + Go `whatsmeow` sidecar) that monitors incoming chats with smart debouncing, summarizes messages via Gemini/ChatGPT/DeepSeek and forwards summaries to a target WhatsApp number, and prepares System-Prompt-driven draft replies requiring Instinct-style human approval (Desktop WhatsApp-native chat UI or WhatsApp quick-reply commands).

**Architecture:** Rust (Tauri v2) acts as the strictly layered core orchestrator (Thin Commands -> Services -> Repositories -> SQLite WAL) communicating with a tiny compiled Go `whatsmeow` sidecar (`wa-bridge`) exclusively over newline-delimited JSON-RPC via `stdin/stdout` (zero open local ports). React 19 renders an Arabic-only (`dir="rtl"`) Windows 11 Fluent Dark/Light UI modeled on the simplicity of WhatsApp Desktop with inline Instinct assistant cards, Microsoft Fluent Icons, IBM Plex Sans Arabic, SQLite-backed Pagination, and Fluent-themed SweetAlert2 dialogs.

**Tech Stack:** Rust 1.100+, Tauri v2, Tokio, SQLx (SQLite WAL), Reqwest (rustls), Keyring (Windows Credential Manager), Governor, Tracing, Go 1.26 (`whatsmeow`), React 19, TypeScript, Vite, Tailwind CSS v4, `@fluentui/react-icons`, `@fontsource/ibm-plex-sans-arabic`, TanStack Query, Zustand, Zod, SweetAlert2, Vitest.

**Spec:** [2026-12-30-whatsapp-automation-design.md](../specs/2026-12-30-whatsapp-automation-design.md)

## Global Constraints

- **Execution Policy on Windows PowerShell 5.1:** Invoke Node package scripts via `npm.cmd` / `npx.cmd` (avoid `npm.ps1` execution policy blocks).
- **Zero Subagents:** Execute all tasks inline directly in the main session per explicit user preference.
- **Zero God Files (SRP):** Keep every file focused on one responsibility across `commands/`, `services/`, `repositories/`, `models/`, `utils/`, and React `features/`.
- **Arabic-Only RTL UI:** `<html lang="ar" dir="rtl">` with Tailwind logical properties (`ms-`, `me-`, `ps-`, `pe-`), `IBM Plex Sans Arabic`, Microsoft Fluent Icons, Windows 11 Fluent Dark & Light themes, WhatsApp-native chat simplicity (NO ERP dashboards or KPI card clutter).
- **Zero Hardcoded Secrets:** Gemini, OpenAI, and DeepSeek API keys are stored strictly in Windows Credential Manager via `keyring` (`com.salama.wa`); never stored in SQLite or logged.
- **Pagination Everywhere:** Approvals, Chats, and Audit Logs use indexed SQLite pagination (`PaginatedResponse<T>`, `page_size <= 100`).
- **Safety & Anti-Ban:** Never send a customer reply without atomic `PENDING -> SENDING` approval; enforce `governor` rate limit + randomized typing delay + strict self-loop exclusion + prompt-injection delimiter isolation.

---

## Target File Structure

```text
e:\whatsapp salama\
├── package.json                    # React 19, Vite, Tailwind v4, Fluent Icons, IBM Plex, SweetAlert2, Vitest
├── index.html                      # <html lang="ar" dir="rtl">
├── src/
│   ├── main.tsx                    # Entrypoint + @fontsource/ibm-plex-sans-arabic
│   ├── styles/fluent.css           # Windows 11 Fluent Dark/Light CSS tokens + SweetAlert2 overrides
│   ├── services/tauriApi.ts        # Typed Tauri invoke() & listen() wrappers
│   ├── store/uiStore.ts            # Zustand store (theme, activeNav, selectedContactId)
│   ├── components/
│   │   ├── IconRail.tsx            # Slim 48px far-right WhatsApp-style Fluent icon rail
│   │   ├── PaginationBar.tsx       # Standardized Arabic RTL pagination bar
│   │   └── FluentAlert.ts          # SweetAlert2 themed mixin (confirmSend, confirmReject, toast)
│   └── features/
│       ├── chats/                  # Simple WhatsApp Chats sidebar + conversation view
│       ├── approvals/              # Inline Instinct AI card (Approve/Clarify/Rewrite/Edit/Reject)
│       ├── prompts/                # System Prompt templates manager & tester
│       ├── settings/               # QR pairing, target summary number, AI provider/keyring, debounce
│       └── logs/                   # Paginated Audit Logs viewer
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json             # externalBin ["binaries/wa-bridge"], tray, plugins
│   ├── migrations/0001_initial.sql # SQLite WAL schema + composite indexes
│   └── src/
│       ├── main.rs / lib.rs        # Tauri bootstrap, state wiring, single-instance, tray
│       ├── models/                 # Domain structs, DTOs, PaginatedResponse, AppError
│       ├── utils/                  # E.164 normalization, short-code generator
│       ├── repositories/           # db.rs + 6 focused sqlx repos
│       ├── services/               # secrets, rate_limiter, filter, debounce, wa_command_parser,
│       │                           # ai/{mod,gemini,openai,deepseek}, approval, sidecar_manager
│       └── commands/               # Thin Tauri IPC controllers (zero business logic)
└── wa-bridge/
    ├── go.mod
    ├── cmd/wa-bridge/main.go       # stdio NDJSON-RPC entrypoint
    └── internal/
        ├── protocol/messages.go    # Typed JSON-RPC requests/responses/events
        └── client/bridge.go        # whatsmeow lifecycle, QR emit, send/receive adapter
```

---

### Task 1: Workspace Bootstrap (Git, Tauri v2, React 19, Tailwind v4, Fluent Icons, IBM Plex, SweetAlert2)

**Files:**
- Create: `package.json`, `vite.config.ts`, `tsconfig.json`, `index.html`
- Create: `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/build.rs`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`
- Create: `src/main.tsx`, `src/App.tsx`, `src/styles/fluent.css`
- Create: `.gitignore`

**Interfaces:**
- Produces: Compilable Tauri v2 + React 19 + Vitest workspace with `cargo check` and `npm.cmd run test` passing.

- [ ] **Step 1: Initialize Git repository and `.gitignore`**

Run:
```powershell
git init
```
Create `.gitignore` ignoring `node_modules/`, `dist/`, `src-tauri/target/`, `src-tauri/binaries/wa-bridge*.exe`, `*.db`, `*.db-wal`, `*.db-shm`, `*.log`.

- [ ] **Step 2: Create frontend `package.json` and install dependencies**

Create `package.json` with:
- Runtime deps: `react`, `react-dom`, `@tauri-apps/api`, `@tauri-apps/plugin-notification`, `@tauri-apps/plugin-shell`, `@fluentui/react-icons`, `@fontsource/ibm-plex-sans-arabic`, `@tanstack/react-query`, `zustand`, `zod`, `sweetalert2`, `qrcode.react`
- Dev deps: `typescript`, `vite`, `@vitejs/plugin-react`, `tailwindcss`, `@tailwindcss/vite`, `@tauri-apps/cli`, `vitest`, `@testing-library/react`, `@testing-library/jest-dom`, `jsdom`

Run: `npm.cmd install`
Expected: Exit code 0 with `node_modules/` populated.

- [ ] **Step 3: Configure `index.html` (Arabic RTL) and Vite/Vitest**

`index.html` must declare `<html lang="ar" dir="rtl">` and title `سلامة واتساب`.
Configure `vite.config.ts` with `@vitejs/plugin-react`, `@tailwindcss/vite`, `clearScreen: false`, `server.port: 1420`, and `test: { environment: 'jsdom', globals: true }`.

- [ ] **Step 4: Scaffold `src-tauri/Cargo.toml`, `tauri.conf.json`, and minimal `lib.rs`**

Add crates: `tauri` (v2, features `tray-icon`), `tauri-plugin-notification`, `tauri-plugin-shell`, `tauri-plugin-single-instance`, `tauri-plugin-autostart`, `tokio` (full), `sqlx` (runtime-tokio, sqlite, migrate), `reqwest` (json, rustls-tls), `serde` (derive), `serde_json`, `thiserror`, `tracing`, `tracing-subscriber` (env-filter, json), `tracing-appender`, `keyring`, `governor`, `chrono`, `rand`, `regex`, `once_cell`.
Dev-dependencies: `wiremock`, `tempfile`.

- [ ] **Step 5: Verify clean baseline build**

Run: `cargo check --manifest-path src-tauri/Cargo.toml` and `npm.cmd run build`
Expected: Both exit 0 with zero errors.

- [ ] **Step 6: Commit**

Run: `git add -A; git commit -m "chore: bootstrap Tauri v2, React 19, Fluent UI, IBM Plex, and SweetAlert2 workspace"`

---

### Task 2: Domain Models, Standardized Errors, Pagination DTO & SQLite WAL Migrations

**Files:**
- Create: `src-tauri/migrations/0001_initial.sql`
- Create: `src-tauri/src/models/mod.rs`
- Create: `src-tauri/src/models/error.rs`
- Create: `src-tauri/src/models/pagination.rs`
- Create: `src-tauri/src/models/entities.rs`
- Create: `src-tauri/src/repositories/mod.rs`
- Create: `src-tauri/src/repositories/db.rs`

**Interfaces:**
- Produces:
  - `AppError` (implements `serde::Serialize` mapping internal faults to sanitized Arabic messages without stack traces)
  - `PageRequest { page: u32, page_size: u32 }` with `validated()` capping `page_size` to `1..=100`
  - `PaginatedResponse<T> { items: Vec<T>, page: u32, page_size: u32, total_items: i64, total_pages: u32 }`
  - `init_db_pool(db_url: &str) -> Result<SqlitePool, AppError>` running pragmas (`WAL`, `foreign_keys=ON`) + `sqlx::migrate!("./migrations")`

- [ ] **Step 1: Write failing unit tests for `PageRequest::validated` and `init_db_pool`**

In `src-tauri/src/repositories/db.rs` `#[cfg(test)]`:
```rust
#[tokio::test]
async fn test_init_db_pool_applies_migrations_and_foreign_keys() {
    let pool = init_db_pool("sqlite::memory:").await.expect("pool init");
    let fk: (i64,) = sqlx::query_as("PRAGMA foreign_keys").fetch_one(&pool).await.unwrap();
    assert_eq!(fk.0, 1);
    let tables: Vec<(String,)> = sqlx::query_as(
        "SELECT name FROM sqlite_master WHERE type='table' AND name='approval_items'"
    ).fetch_all(&pool).await.unwrap();
    assert_eq!(tables.len(), 1);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --manifest-path src-tauri/Cargo.toml test_init_db_pool`
Expected: FAIL (module not yet created).

- [ ] **Step 3: Implement `0001_initial.sql`, `models/*`, and `repositories/db.rs`**

Copy exact DDL and composite indexes from `docs/architecture/database-schema.md` into `src-tauri/migrations/0001_initial.sql`. Seed one default Arabic System Prompt ("ردود عامة احترافية") via `INSERT OR IGNORE` in a `0002_seed_defaults.sql` migration.
Implement `AppError`, `PageRequest`, `PaginatedResponse<T>`, domain enums (`FilterMode`, `AiProviderKind`, `ApprovalStatus`, `ApprovedVia`, `LogLevel`), and `init_db_pool`.

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: PASS.

- [ ] **Step 5: Commit**

Run: `git add src-tauri/migrations src-tauri/src/models src-tauri/src/repositories; git commit -m "feat(db): add SQLite WAL pool, migrations, domain models, and pagination DTOs"`

---

### Task 3: Paginated SQLite Repositories & Atomic Approval Lock

**Files:**
- Create: `src-tauri/src/repositories/contact_repo.rs`
- Create: `src-tauri/src/repositories/message_repo.rs`
- Create: `src-tauri/src/repositories/approval_repo.rs`
- Create: `src-tauri/src/repositories/prompt_repo.rs`
- Create: `src-tauri/src/repositories/settings_repo.rs`
- Create: `src-tauri/src/repositories/audit_log_repo.rs`

**Interfaces:**
- Consumes: `SqlitePool`, `PageRequest`, `PaginatedResponse<T>`, entities from Task 2
- Produces:
  - `ContactRepo::upsert_contact`, `list_paginated`, `update_filter_mode`, `find_by_jid`
  - `MessageRepo::insert_message`, `recent_context_for_contact(contact_id, limit)`
  - `ApprovalRepo::create_pending`, `set_summary_wa_msg_id`, `list_paginated`, `find_by_summary_wa_msg_id`, `find_by_short_code`, `try_acquire_sending_lock(id, final_reply, via) -> Result<bool, AppError>`, `mark_sent`, `mark_failed`, `mark_rejected`, `update_draft_reply`
  - `PromptRepo::list_all`, `get_effective_prompt(contact_id)`, `upsert`, `set_default`, `delete`
  - `SettingsRepo::get_all`, `set_key`
  - `AuditLogRepo::insert`, `list_paginated`

- [ ] **Step 1: Write failing integration tests in `approval_repo.rs`**

Test:
1. `test_atomic_sending_lock_prevents_double_approval` — two concurrent calls to `try_acquire_sending_lock` on the same `PENDING` row yield exactly one `true` and one `false`.
2. `test_approval_pagination_returns_exact_slice_and_totals` — insert 15 items, query `page=2, page_size=5`, assert `items.len() == 5`, `total_items == 15`, `total_pages == 3`.
3. `test_find_by_summary_wa_msg_id` — verifies WhatsApp reply lookup.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --manifest-path src-tauri/Cargo.toml approval_repo`
Expected: FAIL.

- [ ] **Step 3: Implement all 6 repositories with indexed SQL queries (zero N+1)**

Implement clean parameterized `sqlx::query` / `sqlx::query_as` methods in each repo file.

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: PASS.

- [ ] **Step 5: Commit**

Run: `git add src-tauri/src/repositories; git commit -m "feat(repo): implement paginated SQLite repositories and atomic approval lock"`

---

### Task 4: Security Utilities (Keyring Secrets, E.164 Validation, Short-Code, Rate Limiter & Logging)

**Files:**
- Create: `src-tauri/src/utils/mod.rs`
- Create: `src-tauri/src/utils/phone.rs`
- Create: `src-tauri/src/utils/short_code.rs`
- Create: `src-tauri/src/services/mod.rs`
- Create: `src-tauri/src/services/secrets_service.rs`
- Create: `src-tauri/src/services/rate_limiter.rs`
- Create: `src-tauri/src/config/logging.rs`

**Interfaces:**
- Produces:
  - `normalize_e164(raw: &str) -> Result<String, AppError>` and `jid_to_e164(jid: &str) -> Option<String>`
  - `generate_short_code() -> String` (e.g. `#A104`)
  - `SecretsService::set_api_key(provider, key)`, `get_api_key(provider)`, `get_masked_key(provider)`, `delete_api_key(provider)` backed by `keyring::Entry::new("com.salama.wa", key_name)`
  - `OutboundRateLimiter::acquire_slot(&self)` (token-bucket `governor` + human-like jitter helper)
  - `init_tracing(log_dir: &Path)` (daily rotating file appender)

- [ ] **Step 1: Write failing unit tests for E.164 normalization, key masking, and rate limiter**

Test valid Egyptian/international numbers (`+201012345678`, `201012345678@s.whatsapp.net`), reject malformed inputs (`abc`, `123`), test `mask_secret("AIzaSyD1234567890")` -> `"••••••••7890"`.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --manifest-path src-tauri/Cargo.toml utils::phone`
Expected: FAIL.

- [ ] **Step 3: Implement `utils/`, `secrets_service.rs`, `rate_limiter.rs`, and `config/logging.rs`**

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: PASS.

- [ ] **Step 5: Commit**

Run: `git add src-tauri/src/utils src-tauri/src/services/secrets_service.rs src-tauri/src/services/rate_limiter.rs src-tauri/src/config; git commit -m "feat(security): add keyring secrets manager, E.164 validator, rate limiter, and tracing"`

---

### Task 5: Unified AI Provider Trait & Adapters (Gemini, OpenAI ChatGPT, DeepSeek)

**Files:**
- Create: `src-tauri/src/services/ai/mod.rs`
- Create: `src-tauri/src/services/ai/prompt_builder.rs`
- Create: `src-tauri/src/services/ai/gemini.rs`
- Create: `src-tauri/src/services/ai/openai.rs`
- Create: `src-tauri/src/services/ai/deepseek.rs`

**Interfaces:**
- Consumes: `SecretsService`, `AiProviderKind`
- Produces:
  - `#[async_trait] pub trait AiProvider: Send + Sync` with `summarize_and_draft(&self, req: &AiDraftRequest) -> Result<AiDraftResponse, AppError>` and `clarify_message(&self, req: &AiClarifyRequest) -> Result<String, AppError>`
  - `AiDraftResponse { summary_ar: String, suggested_reply: String, intent: String }`
  - `AiOrchestratorService` selecting `GeminiAdapter`, `OpenAiAdapter`, or `DeepSeekAdapter` with retry (3 attempts on 429/5xx) and strict prompt-injection boundary tags (`<untrusted_customer_message>`).

- [ ] **Step 1: Write failing `wiremock` tests for Gemini, OpenAI, and DeepSeek adapters**

Mock HTTP JSON responses for each provider's endpoint (including JSON extraction from markdown fences, HTTP 429 error handling, and `<untrusted_customer_message>` prompt wrapping).

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --manifest-path src-tauri/Cargo.toml services::ai`
Expected: FAIL.

- [ ] **Step 3: Implement `prompt_builder.rs` and all 3 provider adapters**

Use shared `reqwest::Client` with 30s timeout and strict JSON deserialization.

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test --manifest-path src-tauri/Cargo.toml services::ai`
Expected: PASS.

- [ ] **Step 5: Commit**

Run: `git add src-tauri/src/services/ai; git commit -m "feat(ai): implement unified AiProvider trait for Gemini, OpenAI, and DeepSeek"`

---

### Task 6: Filter Service, Smart Debounce Aggregator & Owner WhatsApp Command Parser

**Files:**
- Create: `src-tauri/src/services/filter_service.rs`
- Create: `src-tauri/src/services/debounce_service.rs`
- Create: `src-tauri/src/services/wa_command_parser.rs`

**Interfaces:**
- Produces:
  - `FilterService::evaluate(msg, contact, settings) -> FilterDecision` (`Ignore | OwnerCommand | ProcessCustomer`)
  - `DebounceService::enqueue(contact_jid, msg_id, body, window_secs)` emitting batched `DebouncedBatch` via Tokio channel
  - `WaCommandParser::parse(text: &str, quoted_msg_id: Option<&str>) -> Option<OwnerCommand>` supporting:
    - `موافق` / `1` -> `Approve`
    - `رفض` / `2` -> `Reject`
    - `تعديل: <text>` -> `EditAndApprove(text)`
    - Optional explicit `#A104 موافق` fallback when not using WhatsApp Quote-Reply

- [ ] **Step 1: Write failing unit tests for all 3 services**

Cover:
- Self-message / group / blacklist / whitelist / status broadcast filtering.
- `tokio::time::pause()` test proving 3 rapid messages within 12s emit exactly 1 combined batch.
- Arabic command parsing (`"موافق"`, `" 1 "`, `"رفض"`, `"2"`, `"تعديل: أهلاً بك السعر 400"`, `"#A104 موافق"`, and arbitrary chat text returning `None`).

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --manifest-path src-tauri/Cargo.toml wa_command_parser`
Expected: FAIL.

- [ ] **Step 3: Implement `filter_service.rs`, `debounce_service.rs`, and `wa_command_parser.rs`**

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: PASS.

- [ ] **Step 5: Commit**

Run: `git add src-tauri/src/services/filter_service.rs src-tauri/src/services/debounce_service.rs src-tauri/src/services/wa_command_parser.rs; git commit -m "feat(core): add chat filter, smart debounce aggregator, and WhatsApp command parser"`

---

### Task 7: Isolated Go Sidecar (`wa-bridge` via `whatsmeow`) & Rust `SidecarManager`

**Files:**
- Create: `wa-bridge/go.mod`
- Create: `wa-bridge/internal/protocol/messages.go`
- Create: `wa-bridge/internal/client/bridge.go`
- Create: `wa-bridge/cmd/wa-bridge/main.go`
- Create: `src-tauri/src/services/sidecar_manager.rs`

**Interfaces:**
- Produces:
  - Compiled `src-tauri/binaries/wa-bridge-x86_64-pc-windows-msvc.exe`
  - NDJSON-RPC contract (`connect`, `disconnect`, `logout`, `send_typing`, `send_message` / events `qr_code`, `connected`, `disconnected`, `incoming_message`, `error`)
  - `SidecarManager` (spawns sidecar, correlates request IDs with oneshot channels, restarts on crash with exponential backoff, broadcasts events to Rust services and Tauri frontend)

- [ ] **Step 1: Write Go unit test for JSON-RPC framing in `wa-bridge/internal/protocol/messages_test.go`**

Test marshaling/unmarshaling `RpcRequest`, `RpcResponse`, and `IncomingMessageEvent`.

- [ ] **Step 2: Initialize Go module & install `go.mau.fi/whatsmeow` + `modernc.org/sqlite` (pure-Go SQLite, zero CGO needed on Windows!)**

Run inside `wa-bridge/`:
```powershell
go mod init salama-wa/wa-bridge
go get go.mau.fi/whatsmeow modernc.org/sqlite
```

- [ ] **Step 3: Implement `protocol/messages.go`, `client/bridge.go`, and `cmd/wa-bridge/main.go`**

Use `modernc.org/sqlite` with `file:<path>?_pragma=foreign_keys(1)&_pragma=journal_mode(WAL)` so `wa-bridge` compiles cleanly on Windows without requiring MinGW/CGO!

- [ ] **Step 4: Build & test `wa-bridge` and implement `sidecar_manager.rs`**

Run:
```powershell
go test ./...
go build -ldflags="-s -w" -o ..\src-tauri\binaries\wa-bridge-x86_64-pc-windows-msvc.exe ./cmd/wa-bridge
```
Expected: Tests PASS and single native `.exe` produced (~15–20 MB).

- [ ] **Step 5: Commit**

Run: `git add wa-bridge src-tauri/src/services/sidecar_manager.rs; git commit -m "feat(whatsapp): add isolated Go whatsmeow sidecar and Rust stdio JSON-RPC manager"`

---

### Task 8: Hybrid Approval Orchestrator & Thin Tauri IPC Command Controllers

**Files:**
- Create: `src-tauri/src/services/approval_service.rs`
- Create: `src-tauri/src/commands/mod.rs`
- Create: `src-tauri/src/commands/connection_cmd.rs`
- Create: `src-tauri/src/commands/approval_cmd.rs`
- Create: `src-tauri/src/commands/chat_cmd.rs`
- Create: `src-tauri/src/commands/prompt_cmd.rs`
- Create: `src-tauri/src/commands/settings_cmd.rs`
- Create: `src-tauri/src/commands/logs_cmd.rs`
- Modify: `src-tauri/src/lib.rs` (wire AppState, background workers, and `tauri::generate_handler!`)

**Interfaces:**
- Consumes: All repositories, `AiOrchestratorService`, `SidecarManager`, `OutboundRateLimiter`, `SecretsService`
- Produces: Tauri commands:
  - Connection: `wa_connect`, `wa_disconnect`, `wa_logout`, `wa_get_status`
  - Approvals: `list_approvals`, `approve_item`, `reject_item`, `clarify_item`, `regenerate_draft`, `retry_failed_item`
  - Chats: `list_chats`, `list_chat_messages`, `send_manual_message`, `update_contact_filter`
  - Prompts: `list_prompts`, `save_prompt`, `set_default_prompt`, `delete_prompt`, `test_prompt`
  - Settings: `get_settings`, `update_settings`, `save_ai_api_key`, `get_ai_api_key_status`
  - Logs: `list_audit_logs`

- [ ] **Step 1: Write failing tests for `ApprovalService` (summary formatting + atomic approval + WhatsApp quick-reply handling)**

Test that `format_summary_message` includes short code `#A104`, sender name & phone, summary, suggested reply, and Arabic quick-reply instructions; test concurrent approval yields single send.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --manifest-path src-tauri/Cargo.toml approval_service`
Expected: FAIL.

- [ ] **Step 3: Implement `approval_service.rs`, all 6 thin command controllers, and wire `lib.rs`**

- [ ] **Step 4: Run full Rust test suite**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: All Rust tests PASS.

- [ ] **Step 5: Commit**

Run: `git add src-tauri/src; git commit -m "feat(backend): wire hybrid approval service and thin Tauri IPC command controllers"`

---

### Task 9: Frontend Foundation (Fluent Dark/Light RTL Shell, IBM Plex, Slim Icon Rail, PaginationBar, SweetAlert2)

**Files:**
- Create: `src/styles/fluent.css`
- Create: `src/types/api.ts`
- Create: `src/services/tauriApi.ts`
- Create: `src/store/uiStore.ts`
- Create: `src/components/IconRail.tsx`
- Create: `src/components/PaginationBar.tsx`
- Create: `src/components/FluentAlert.ts`
- Create: `src/components/__tests__/PaginationBar.test.tsx`

**Interfaces:**
- Produces:
  - CSS variables for Windows 11 Fluent Dark (`[data-theme="dark"]`) and Light (`[data-theme="light"]`) + SweetAlert2 theme class `.fluent-swal-popup`
  - `PaginationBar` component (Arabic RTL, `عرض X–Y من Z`, Fluent chevrons, page size selector)
  - `FluentAlert` helper (`confirmSendReply`, `confirmRejectDraft`, `confirmDanger`, `showToast`) wrapping `sweetalert2`

- [ ] **Step 1: Write failing Vitest test for `PaginationBar`**

Verify Arabic range text (`عرض 1–10 من 32`), disabled Previous button on page 1, and `onPageChange(2)` on clicking Next.

- [ ] **Step 2: Run Vitest to verify failure**

Run: `npm.cmd run test -- PaginationBar`
Expected: FAIL.

- [ ] **Step 3: Implement `fluent.css`, `tauriApi.ts`, `uiStore.ts`, `IconRail.tsx`, `PaginationBar.tsx`, and `FluentAlert.ts`**

- [ ] **Step 4: Run Vitest to verify pass**

Run: `npm.cmd run test`
Expected: PASS.

- [ ] **Step 5: Commit**

Run: `git add src; git commit -m "feat(ui): add Arabic RTL Fluent Dark/Light theme, slim icon rail, pagination, and SweetAlert2"`

---

### Task 10: WhatsApp-Native Chat View & Inline Instinct Assistant Card

**Files:**
- Create: `src/features/chats/ChatsPage.tsx`
- Create: `src/features/chats/ChatListSidebar.tsx`
- Create: `src/features/chats/ChatThreadView.tsx`
- Create: `src/features/chats/ChatComposer.tsx`
- Create: `src/features/approvals/InstinctAssistantCard.tsx`
- Create: `src/hooks/useRealtimeEvents.ts`
- Create: `src/features/approvals/__tests__/InstinctAssistantCard.test.tsx`

**Interfaces:**
- Consumes: `tauriApi`, `PaginationBar`, `FluentAlert`
- Produces: The primary WhatsApp-simple 2-pane RTL chat workspace matching the approved Nano Banana Dark & Light mockups:
  - Right column: Search + `الكل` / `بانتظار موافقة` pills + simple WhatsApp chat rows + subtle `PaginationBar`
  - Left column: Familiar chat bubbles + inline `InstinctAssistantCard` (`اعتماد وإرسال` with SweetAlert2 confirmation, `توضيح أكتر`, `إعادة صياغة`, `تعديل` dropping text into `ChatComposer`, `رفض`) + normal bottom message composer bar
  - Real-time Tauri event listener invalidating TanStack Query caches on `approval:created`, `approval:updated`, `message:received`, `wa:status`

- [ ] **Step 1: Write failing Vitest test for `InstinctAssistantCard`**

Test rendering summary, "تم إرسال الملخص لرقمك ✓" badge, suggested reply, and clicking `تعديل`, `توضيح أكتر`, and `اعتماد وإرسال` (asserting `FluentAlert.confirmSendReply` is invoked).

- [ ] **Step 2: Run test to verify failure**

Run: `npm.cmd run test -- InstinctAssistantCard`
Expected: FAIL.

- [ ] **Step 3: Implement all chat & Instinct assistant components + real-time hook**

- [ ] **Step 4: Run Vitest to verify pass**

Run: `npm.cmd run test`
Expected: PASS.

- [ ] **Step 5: Commit**

Run: `git add src/features/chats src/features/approvals src/hooks; git commit -m "feat(ui): implement WhatsApp-native chat workspace with inline Instinct assistant card"`

---

### Task 11: System Prompts Manager, WhatsApp QR Pairing, Settings & Paginated Audit Logs

**Files:**
- Create: `src/features/prompts/PromptsPage.tsx`
- Create: `src/features/settings/SettingsPage.tsx`
- Create: `src/features/settings/WhatsAppQrPanel.tsx`
- Create: `src/features/settings/settingsSchema.ts` (Zod validation for E.164 target phone, debounce 3–60s)
- Create: `src/features/logs/LogsPage.tsx`
- Create: `src/features/settings/__tests__/settingsSchema.test.ts`
- Modify: `src/App.tsx` (connect navigation rail to Chats, Prompts, QR/Settings, Logs)

**Interfaces:**
- Consumes: `tauriApi`, `PaginationBar`, `FluentAlert`, `qrcode.react`, `zod`
- Produces: Complete multi-view navigation for System Prompt authoring/testing, QR code scanning & session disconnect, AI provider selection (`Gemini / ChatGPT / DeepSeek`) + masked Keyring API key save, Target Summary Phone configuration, filter toggles, and paginated Audit Logs.

- [ ] **Step 1: Write failing Vitest test for `settingsSchema`**

Test valid E.164 phone (`+201098765412`) passes, invalid phone (`01098`) fails with Arabic validation message, debounce out of bounds (`1` or `120`) fails.

- [ ] **Step 2: Run test to verify failure**

Run: `npm.cmd run test -- settingsSchema`
Expected: FAIL.

- [ ] **Step 3: Implement Prompts, QR/Settings, and Logs pages and wire `App.tsx`**

- [ ] **Step 4: Run Vitest & TypeScript check**

Run: `npm.cmd run test` and `npx.cmd tsc --noEmit`
Expected: PASS with zero TS errors.

- [ ] **Step 5: Commit**

Run: `git add src; git commit -m "feat(ui): add System Prompts manager, WhatsApp QR pairing, settings, and paginated logs"`

---

### Task 12: Desktop System Tray, Single-Instance Guard, Notifications & Final Verification

**Files:**
- Modify: `src-tauri/src/lib.rs` (System Tray menu: "فتح سلامة واتساب" / "إنهاء", minimize-to-tray on close, `tauri-plugin-single-instance`, native Windows 11 notification on `approval:created`)
- Modify: `src-tauri/tauri.conf.json` (window title `سلامة واتساب`, default size `1200x780`, min size `960x640`, icon & sidecar bundle config)

**Interfaces:**
- Produces: Production-ready Windows desktop application verified end-to-end.

- [ ] **Step 1: Wire System Tray, Single-Instance, and Notification triggers in `lib.rs`**

- [ ] **Step 2: Run full automated verification suite**

Run all 4 verification commands:
```powershell
cargo test --manifest-path src-tauri/Cargo.toml
go test ./... # inside wa-bridge
npm.cmd run test
npm.cmd run build
```
Expected: Every single test suite and production frontend build exits 0.

- [ ] **Step 3: Verify Tauri desktop debug build**

Run: `npx.cmd tauri build --debug --no-bundle`
Expected: Compiles clean native `salama-wa.exe` with `wa-bridge` sidecar bundled.

- [ ] **Step 4: Final Commit**

Run: `git add -A; git commit -m "feat(desktop): add system tray, single-instance lock, notifications, and verify full build"`
