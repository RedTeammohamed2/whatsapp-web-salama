# المعمارية وتدفقات النظام (System Architecture & Data Flows)

يوضح هذا المستند البنية الطبقية لبرنامج **Salama WA**، وبروتوكول التواصل المعزول بين نواة Rust و Sidecar واتساب (`whatsmeow`)، وتدفق البيانات الكامل لعمليتي التلخيص والموافقة الهجينة (Hybrid Approval).

---

## 1. المخطط العام للطبقات (Layered System Architecture)

```mermaid
flowchart TB
    subgraph UI["Frontend — React 19 + TypeScript (Arabic RTL / Fluent)"]
        Hub["لوحة الموافقات\n(Approval Hub + Pagination)"]
        Prompts["إدارة System Prompts"]
        Settings["الإعدادات وربط QR"]
        Alerts["FluentAlert (SweetAlert2)"]
    end

    subgraph IPC["Tauri v2 IPC Bridge (Commands & Events)"]
        Cmds["Thin Controllers\n(src-tauri/src/commands)"]
    end

    subgraph Core["Rust Core Services (Non-Blocking Tokio)"]
        Filter["FilterService\n(Groups / Allow-Deny / Anti-Loop)"]
        Debounce["DebounceAggregatorService\n(Per-Contact Batch Window)"]
        AI["AiOrchestratorService\n(Unified AiProvider Trait)"]
        Approval["ApprovalService\n(Atomic State Machine)"]
        Parser["WaCommandParser\n(Owner Quick-Reply Parser)"]
        Limiter["RateLimiter (governor)\n(Anti-Ban + Typing Jitter)"]
    end

    subgraph Infra["Infrastructure & Security"]
        Repo["SQLite Repositories\n(sqlx WAL + Indexed Pagination)"]
        Keyring["Windows Credential Manager\n(keyring API Secrets)"]
        Logs["Structured Tracing\n(Rotating Audit Logs)"]
    end

    subgraph Sidecar["Isolated Go Sidecar (wa-bridge)"]
        WM["whatsmeow Engine\n(Noise / Signal Multi-Device)"]
    end

    subgraph External["External APIs"]
        WA["WhatsApp Servers"]
        Gemini["Google Gemini API"]
        OpenAI["OpenAI ChatGPT API"]
        DeepSeek["DeepSeek API"]
    end

    UI <--> IPC
    IPC <--> Core
    Core <--> Repo
    AI <--> Keyring
    Core --> Logs
    AI --> Gemini
    AI --> OpenAI
    AI --> DeepSeek
    Core <== "NDJSON over stdio\n(Zero Open Ports)" ==> WM
    WM <--> WA
```

---

## 2. تسلسل عملية التلخيص والموافقة الهجينة (End-to-End Sequence)

```mermaid
sequenceDiagram
    autonumber
    participant C as عميل واتساب (Customer)
    participant S as Go Sidecar (whatsmeow)
    participant R as Rust Core (Debounce + Filter)
    participant AI as AI Provider (Gemini/OpenAI/DeepSeek)
    participant DB as SQLite (WAL)
    participant O as رقمك الهدف (Owner WhatsApp)
    participant UI as واجهة البرنامج (React + Fluent)

    C->>S: إرسال رسالة (أو عدة رسائل متتالية)
    S->>R: JSON-RPC Event: incoming_message
    R->>R: FilterService (تجاهل الجروبات/البلوك/رسائل البوت)
    R->>DB: حفظ الرسالة في جدول messages
    R->>R: تجميع الرسائل خلال نافذة Debounce (مثلاً 12 ثانية)
    R->>DB: قراءة آخر سياق المحادثة + System Prompt النشط
    R->>AI: طلب JSON منظم (ملخص عربي + رد مقترح)
    AI-->>R: { summary_ar, suggested_reply, intent }
    R->>DB: إنشاء approval_item بحالة PENDING وكود #A104
    R->>S: إرسال رسالة الملخص والرد المقترح إلى رقمك الهدف
    S->>O: 📩 ملخص (#A104) + اسم ورقم العميل + الرد المقترح
    S-->>R: إرجاع summary_wa_msg_id
    R->>DB: حفظ summary_wa_msg_id للربط بالرد السريع
    R-->>UI: Tauri Event (approval:created) + إشعار Windows 11

    alt الموافقة من تطبيق الديسكتوب
        UI->>R: Command: approve_item(#A104, optional_edited_text)
    else الموافقة بالرد السريع من واتساب (Hybrid)
        O->>S: Reply على رسالة الملخص: "موافق" أو "1" أو "تعديل: ..."
        S->>R: JSON-RPC Event: incoming_message (from target phone)
        R->>R: WaCommandParser يطابق quoted_msg_id مع #A104
    end

    R->>DB: Atomic Lock: UPDATE status='SENDING' WHERE status='PENDING'
    R->>R: RateLimiter + تأخير بشري طبيعي (1.5–3.5 ثانية)
    R->>S: send_typing ثم send_message إلى العميل
    S->>C: إرسال الرد المعتمد
    R->>DB: تحديث الحالة إلى SENT + تسجيل approved_via
    R-->>UI: Tauri Event (approval:updated) + تحديث فوري للجدول
```

---

## 3. آلة حالات الموافقة (Approval State Machine — Instinct Model)

```mermaid
stateDiagram-v2
    [*] --> PENDING : AI يجهز الملخص والمسودة
    PENDING --> SENDING : موافقة ذرية (Desktop أو WhatsApp)
    PENDING --> REJECTED : رفض (Desktop أو WhatsApp)
    PENDING --> EXPIRED : انتهاء صلاحية المسودة (اختياري مثلاً 48 ساعة)
    SENDING --> SENT : تم الإرسال بنجاح للعميل
    SENDING --> FAILED : فشل الإرسال (انقطاع اتصال/خطأ نقل)
    FAILED --> SENDING : إعادة محاولة يدوية من المستخدم
    SENT --> [*]
    REJECTED --> [*]
    EXPIRED --> [*]
```

---

## 4. عقد التواصل مع Go Sidecar (`stdio` JSON-RPC 2.0)

يُدار `wa-bridge.exe` كعملية فرعية عبر `tauri-plugin-shell` (`externalBin`). كل رسالة سطر JSON واحد ينتهي بـ `\n`:

### أوامر Rust → Sidecar
```json
{"jsonrpc":"2.0","id":"req-1","method":"connect","params":{"session_db_path":"C:/Users/.../wa_session.db"}}
{"jsonrpc":"2.0","id":"req-2","method":"send_typing","params":{"jid":"201012345678@s.whatsapp.net","state":"composing"}}
{"jsonrpc":"2.0","id":"req-3","method":"send_message","params":{"jid":"201012345678@s.whatsapp.net","text":"أهلاً بك!","quoted_msg_id":null}}
```

### أحداث Sidecar → Rust
```json
{"jsonrpc":"2.0","method":"event:qr_code","params":{"qr_data":"2@...","expires_in_sec":60}}
{"jsonrpc":"2.0","method":"event:connected","params":{"self_jid":"201099999999@s.whatsapp.net","push_name":"Salama"}}
{"jsonrpc":"2.0","method":"event:incoming_message","params":{"wa_msg_id":"3EB0...","sender_jid":"201012345678@s.whatsapp.net","sender_name":"أحمد محمد","is_group":false,"from_me":false,"text":"بكام الباقة؟","quoted_msg_id":null,"timestamp":1798660000}}
```
