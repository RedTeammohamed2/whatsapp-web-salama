# Salama WA — Master Architectural Design Specification

**Date:** 2026-12-30  
**Status:** Draft for User Review  
**Classification:** Architectural (Greenfield Desktop Application)  
**Target OS:** Windows 11 / Windows 10 (x64)

---

## 1. Executive Summary & Goals

**Salama WA** is a lightweight, enterprise-grade Windows desktop automation application for personal/business WhatsApp accounts (via Linked Device QR pairing). It performs two strictly focused, high-reliability automation workflows:

1. **Incoming Chat Monitoring, AI Summarization & Forwarding:**
   - Monitors incoming WhatsApp chats in real time with configurable filters (group exclusion, contact whitelist/blacklist) and smart message batching (debounce window).
   - Sends batched message context to a configurable AI provider (**Google Gemini**, **OpenAI ChatGPT**, or **DeepSeek**).
   - Forwards a structured Arabic summary—including the sender's name and phone number—to a user-selected target WhatsApp number.
2. **System-Prompt-Driven Auto-Drafting with Hybrid Human-in-the-Loop Approval (Instinct-Style):**
   - Simultaneously drafts a tailored reply governed by structured, user-authored **System Prompts** managed inside the application.
   - **Never auto-sends without explicit human approval.** Every draft enters an atomic approval workflow (`PENDING`) and can be **Approved**, **Edited & Approved**, or **Rejected** via either:
     - The **Desktop Approval Hub** (Windows 11 Fluent Arabic RTL UI + native desktop notifications + SweetAlert2 confirmations), OR
     - **WhatsApp Quick-Reply Commands** sent by replying to the forwarded summary message from the user's designated target WhatsApp number.

### Non-Goals (YAGNI Boundaries)
- No bulk marketing blasts, cold-outreach campaigns, or spam broadcast features.
- No multi-language UI switcher (strictly **Arabic RTL** interface per user specification).
- No cloud backend, external database server, or SaaS telemetry; all state stays 100% local on the user's machine.
- No headless Chromium/Puppeteer automation (ensures lightweight RAM footprint ~45–70 MB).

---

## 2. Technology Stack

### 2.1 Core Stack (User-Specified)
| Layer | Technology | Role |
| :--- | :--- | :--- |
| Desktop Shell | **Tauri v2** | Lightweight native Windows WebView2 host, IPC commands/events, system tray, native notifications |
| Core Backend | **Rust (2021/2024)** | Async orchestrator, layered business logic, AI clients, rate limiter, approval state machine, SQLite repository |
| Frontend UI | **React 19 + TypeScript** | Modular RTL Arabic interface with strict compile-time typing |
| Icons | **Microsoft Fluent Icons** (`@fluentui/react-icons`) | Consistent Windows 11 native iconography (Regular/Filled states) |
| Typography | **IBM Plex Sans Arabic** (`@fontsource/ibm-plex-sans-arabic`) | Self-hosted Arabic & numeral typography (offline-ready, zero FOUT) |
| Persistence | **SQLite** (via async `sqlx` in `WAL` mode) | Local relational storage with composite indexes |
| Data Navigation | **Indexed Pagination** | Server-side (SQLite) paginated queries across Approvals, Chats, and Audit Logs |
| Dialogs & Alerts | **SweetAlert2** | Fluent-styled RTL confirmation dialogs and status toasts |

### 2.2 Complementary Enterprise Technologies
| Category | Crate / Package | Purpose |
| :--- | :--- | :--- |
| WhatsApp Engine | **Go Sidecar (`whatsmeow`)** | Battle-tested Multi-Device Noise/Signal protocol binary (~15 MB), zero runtime deps, isolated via `stdio` JSON-RPC |
| Async Runtime | `tokio` | Non-blocking I/O, per-contact debounce timers, bounded MPSC channels, graceful shutdown |
| HTTP & AI Client | `reqwest` (rustls) | Pooled TLS HTTP client with timeouts, retries, and exponential backoff for Gemini, OpenAI, and DeepSeek |
| Secrets Storage | `keyring` | Stores AI API keys exclusively in **Windows Credential Manager** (zero plaintext secrets) |
| Rate Limiting | `governor` | Token-bucket rate limiting for outbound WhatsApp anti-ban protection & AI API quota protection |
| Validation | `validator` (Rust) + `zod` (React) | Boundary input sanitization, E.164 phone parsing, prompt length and payload caps |
| Observability | `tracing` + `tracing-appender` | Structured level-based logging (`INFO`, `WARN`, `ERROR`) with daily rotating log files |
| Desktop UX | `tauri-plugin-notification`, `tauri-plugin-autostart`, `tauri-plugin-single-instance`, Tray Icon | Background operation, native Windows 11 toasts, single-instance session protection |
| Styling & State | **Tailwind CSS v4**, **TanStack Query**, **Zustand** | RTL logical properties, Fluent Dark/Light CSS tokens, cached pagination queries, lightweight UI state |

---

## 3. Modular Layered Architecture (Zero God Files)

Both backend and frontend enforce strict Single-Responsibility Principle (SRP) boundaries:

```text
e:\whatsapp salama\
├── docs/                           # Architecture specs, schemas, UI/UX design system & mockups
├── wa-bridge/                      # Isolated Go Sidecar (whatsmeow transport adapter ONLY)
│   ├── cmd/wa-bridge/main.go       # Entrypoint, stdio JSON-RPC loop, signal handling
│   ├── internal/client/            # whatsmeow client lifecycle, QR generation, reconnect
│   ├── internal/protocol/          # Typed JSON-RPC request/response/event structs
│   └── internal/store/             # Isolated whatsmeow SQLite session store
├── src-tauri/src/                  # Rust Core Application
│   ├── main.rs / lib.rs            # Tauri bootstrap, DI container wiring, plugin registration
│   ├── config/                     # Runtime constants, app paths, defaults
│   ├── models/                     # Domain entities, DTOs, enums, error types
│   ├── middleware/                 # Validation, rate-limiting wrappers, sanitized error mapping
│   ├── repositories/               # Isolated SQLite sqlx queries (one repo per aggregate)
│   │   ├── db.rs                   # Pool init, WAL pragma, sqlx migrations runner
│   │   ├── contact_repo.rs
│   │   ├── message_repo.rs
│   │   ├── approval_repo.rs
│   │   ├── prompt_repo.rs
│   │   ├── settings_repo.rs
│   │   └── audit_log_repo.rs
│   ├── services/                   # Core business logic & orchestrators
│   │   ├── sidecar_manager.rs      # Spawns/supervises wa-bridge, restarts with backoff
│   │   ├── debounce_service.rs     # Per-contact message aggregation timers
│   │   ├── filter_service.rs       # Group/Whitelist/Blacklist/Self-loop filtering
│   │   ├── ai/                     # Unified AiProvider trait + adapters
│   │   │   ├── mod.rs              # AiProvider trait, prompt builder, JSON schema parser
│   │   │   ├── gemini.rs           # Google Gemini GenerateContent adapter
│   │   │   ├── openai.rs           # OpenAI Chat Completions adapter
│   │   │   └── deepseek.rs         # DeepSeek OpenAI-compatible adapter
│   │   ├── approval_service.rs     # Atomic Instinct-style approval state machine
│   │   ├── wa_command_parser.rs    # Parses WhatsApp quick-reply commands from target number
│   │   ├── secrets_service.rs      # Windows Credential Manager wrapper (keyring)
│   │   └── rate_limiter.rs         # Anti-ban outbound queue + human-like jitter
│   ├── commands/                   # Thin Tauri IPC controllers (zero business logic)
│   │   ├── connection_cmd.rs
│   │   ├── approval_cmd.rs
│   │   ├── chat_cmd.rs
│   │   ├── prompt_cmd.rs
│   │   ├── settings_cmd.rs
│   │   └── logs_cmd.rs
│   └── utils/                      # Pure helpers (E.164 normalization, short-code generator)
└── src/                            # React 19 + TypeScript Frontend (Arabic RTL)
    ├── app/                        # Providers (QueryClient, ThemeProvider), Router/Layout
    ├── components/                 # Reusable Fluent UI primitives
    │   ├── PaginationBar.tsx       # Standardized RTL pagination control
    │   ├── FluentAlert.ts          # SweetAlert2 wrapper themed for Fluent Dark/Light RTL
    │   ├── StatusBadge.tsx
    │   └── NavigationRail.tsx
    ├── features/                   # Feature-sliced UI modules
    │   ├── approvals/              # Main Approval Hub (split-view queue + preview/editor)
    │   ├── prompts/                # System Prompt library & tester
    │   ├── chats/                  # Monitored contacts & whitelist/blacklist filters
    │   ├── connection/             # WhatsApp QR pairing & connection health
    │   ├── settings/               # Target phone, AI provider/key, debounce, theme
    │   └── logs/                   # Paginated audit log viewer
    ├── hooks/                      # Tauri event listeners & typed query hooks
    ├── services/                   # Typed Tauri `invoke` IPC wrappers
    └── styles/                     # Fluent Dark/Light CSS tokens & IBM Plex Arabic imports
```

---

## 4. Core Functional Flows & Contracts

### 4.1 Sidecar IPC Protocol (`stdio` JSON-RPC 2.0)
- Communication uses newline-delimited JSON (NDJSON) over the child process's `stdin` and `stdout` (`stderr` is captured exclusively by Rust `tracing`).
- **Zero local TCP/HTTP ports are opened**, eliminating local port-hijacking and firewall prompt issues.
- **Rust → Sidecar Requests:** `connect`, `disconnect`, `logout`, `send_message`, `send_typing`, `get_status`.
- **Sidecar → Rust Events:** `qr_code`, `connected`, `disconnected`, `incoming_message`, `message_ack`, `error`.

### 4.2 Incoming Message Pipeline (Monitor → Debounce → AI → Summarize & Draft)
1. **Receive & Guard:** Sidecar emits `incoming_message`. `FilterService` immediately rejects:
   - Messages sent by the bot itself (`from_me == true`) or matching an outbound bot message ID (prevents infinite loops).
   - Status broadcasts (`status@broadcast`) and newsletters.
   - Messages from groups if `ignore_groups == true`.
   - Messages from `BLACKLIST` contacts (or non-`WHITELIST` contacts when whitelist-only mode is enabled).
2. **Owner Command Intercept:** If `sender_phone_e164 == target_summary_phone_e164`, the message is routed to `WaCommandParser` instead of summarization.
3. **Smart Debounce Batching:** `DebounceService` appends the message to SQLite (`messages`) and starts/resets a per-contact Tokio timer (default `12s`, configurable `3s–60s`). If a customer sends 4 rapid consecutive texts, they are merged into a single coherent context batch.
4. **Unified AI Orchestration (`AiProvider` Trait):**
   - Builds a strictly structured prompt combining:
     - Active **System Prompt** (contact-specific override if configured, otherwise the default active System Prompt).
     - Last $N$ messages of conversation history (default 6 messages, truncated to payload cap).
     - Explicit prompt-injection boundary tags (`<untrusted_customer_message>...</untrusted_customer_message>`).
   - Requests strict JSON output: `{ "summary_ar": string, "suggested_reply": string, "intent": string, "confidence": number }`.
   - Supports switching seamlessly between **Gemini**, **OpenAI ChatGPT**, and **DeepSeek** using the API key retrieved from Windows Credential Manager.
5. **Persist Approval Item & Forward Summary:**
   - Creates an `approval_items` record with status `PENDING` and a unique human-friendly short code (e.g., `#A104`).
   - Sends a formatted Arabic summary message to `target_summary_phone_e164` containing:
     - Short code (`#A104`), sender display name + E.164 phone number, AI summary, AI suggested reply, and quick-reply instructions.
   - Stores the returned `summary_wa_msg_id` on the `approval_items` row for reply-matching.
   - Emits a Tauri event `approval:created` so React updates immediately and triggers a native Windows 11 notification.

### 4.3 Hybrid Instinct-Style Approval Workflow
Every `approval_item` obeys an atomic state machine enforced via SQLite conditional update (`UPDATE approval_items SET status = 'SENDING' WHERE id = ? AND status = 'PENDING'`):

- **Path A — Desktop UI Approval (WhatsApp-Native + Instinct Inline Chat UX):** The app intentionally mirrors the simplicity of **WhatsApp Desktop for Windows 11** (NO ERP dashboards or KPI card clutter). Inside the familiar chat thread, an inline Instinct-style assistant card displays the forwarded summary and AI draft with direct action buttons backed by dedicated Tauri commands:
  - **اعتماد وإرسال** (`approve_item`) — optionally guarded by a Fluent-themed **SweetAlert2** confirmation dialog before dispatching to the customer.
  - **توضيح أكتر** (`clarify_item`) — invokes `AiOrchestratorService` privately to expand context, customer intent, and key points inside the card without sending anything to the customer.
  - **إعادة صياغة** (`regenerate_draft`) — generates an alternative reply draft using the active System Prompt (or a user-selected tone tweak).
  - **تعديل** — copies the draft directly into the bottom WhatsApp composer bar for freehand editing before sending.
  - **رفض** (`reject_item`) — dismisses the draft cleanly (with optional SweetAlert2 confirmation).
- **Path B — WhatsApp Quick-Reply Approval:** User replies directly to the forwarded summary message on WhatsApp (matched via `quoted_message_id == summary_wa_msg_id`) or sends a message referencing `#A104`:
  - `موافق` or `1` → Approves & sends `suggested_reply`.
  - `رفض` or `2` → Marks `REJECTED` (sends confirmation emoji/note to target number).
  - `تعديل: <نص الرد>` → Saves custom text as `final_reply` and sends it to the customer.
- **Idempotency Guarantee:** Because transitioning `PENDING → SENDING` uses an atomic SQLite row update checking `rows_affected() == 1`, concurrent approvals from Desktop and WhatsApp can **never** double-send a reply.
- **Anti-Ban Delivery:** Approved replies pass through `RateLimiter` (`governor`), send a `composing` presence indicator, wait a randomized human-like delay (`1500ms–3500ms`), then dispatch the reply via `wa-bridge` and transition status to `SENT` (or `FAILED` with retry action).

---

## 5. Data Model & Pagination

Full DDL and index definitions are documented in [database-schema.md](../architecture/database-schema.md). Summary of tables:
- `contacts` — Normalized WhatsApp contacts, E.164 numbers, and filter rules (`DEFAULT | WHITELIST | BLACKLIST`).
- `messages` — Message log indexed by `(contact_id, timestamp DESC)` for fast context windows and chat history pagination.
- `approval_items` — Core approval queue indexed by `(status, created_at DESC)`, `short_code`, and `summary_wa_msg_id`.
- `system_prompts` — User-managed prompt templates with active/default flags and category tags.
- `app_settings` — Non-sensitive configuration key-value store.
- `audit_logs` — Level-indexed structured operational logs (`INFO | WARN | ERROR`).

All list endpoints accept `{ page: u32, page_size: u32, search?: String, status?: String }` (validated with `page_size` capped at `100`) and return a standardized `PaginatedResponse<T>` (`items`, `page`, `page_size`, `total_items`, `total_pages`).

---

## 6. Security, Privacy & Reliability

1. **Zero Hardcoded Secrets:** API keys for Gemini, OpenAI, and DeepSeek are persisted strictly via OS **Windows Credential Manager** (`keyring` crate) under service namespace `com.salama.wa`. Keys are never stored in SQLite, never serialized to frontend logs, and only returned masked (e.g., `••••••••9a3f`) to verify presence.
2. **Input Sanitization & Boundary Validation:** All Tauri commands validate phone numbers (strict E.164 regex), cap prompt lengths (`<= 8,000 chars`) and reply lengths (`<= 4,096 chars`), and use parameterized `sqlx` queries exclusively (zero SQL injection surface).
3. **Prompt Injection Mitigation:** Customer messages are isolated inside explicit delimiter tags with system instructions reinforcing data-only treatment, and AI responses are parsed via strict JSON schema deserialization with safe fallback.
4. **Anti-Ban Protection:** Token-bucket outbound limiter (default max 10 replies/min), randomized typing jitter, strict self-message exclusion, and single-instance lock (`tauri-plugin-single-instance`) to prevent WhatsApp multi-session conflicts.
5. **Centralized Graceful Error Handling:** Rust `AppError` enum maps internal errors (`sqlx`, `reqwest`, sidecar IPC, `keyring`) into safe Arabic user-facing error codes/messages without leaking stack traces. Full technical details are written to rotating `tracing` log files.
6. **Sidecar Supervision:** If `wa-bridge` exits unexpectedly, `SidecarManager` restarts it with exponential backoff (up to 5 attempts), emits `wa:reconnecting` / `wa:disconnected` events to React, and never crashes the desktop shell.

---

## 7. Testing & Verification Strategy

- **Rust Unit Tests (`cargo test`):**
  - `WaCommandParser` tests (Arabic commands `موافق`, `1`, `رفض`, `2`, `تعديل: ...`, short-code matching, invalid commands, non-owner rejection).
  - `FilterService` tests (group exclusion, whitelist/blacklist precedence, self-loop rejection).
  - `DebounceService` tests (tokio virtual clock `tokio::time::pause` verifying rapid message batching).
  - `AiProvider` adapter tests with `wiremock` mocked HTTP responses for Gemini, OpenAI, and DeepSeek (success, malformed JSON, 429 rate limit, timeout).
  - `ApprovalService` concurrency test verifying atomic lock prevents duplicate sends.
- **SQLite Repository Integration Tests:** In-memory SQLite (`sqlite::memory:`) running full migrations to test pagination counts, index queries, and atomic status transitions.
- **Go Sidecar Unit Tests (`go test ./...`):** JSON-RPC framing, serialization, and event dispatch tests.
- **Frontend Tests (Vitest + React Testing Library):** `PaginationBar`, `ApprovalCard` state rendering, `Zod` form validation, and `FluentAlert` SweetAlert2 invocation mocks.
