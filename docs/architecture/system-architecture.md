# المعمارية وتدفقات النظام (System Architecture & Data Flows)

يوضح هذا المستند البنية الطبقية لبرنامج **Salama WA**، وآلية **المزامنة التلقائية** مع واتساب (`HistorySync` + `ContactsSync` + فك تشفير معرفات `@lid`)، وفصل طبقة الحفظ والمزامنة عن طبقة فلترة الذكاء الاصطناعي، وتدفق الموافقة الهجينة (Hybrid Approval).

---

## 1. المخطط العام للطبقات (Layered System Architecture)

```mermaid
flowchart TB
    subgraph UI["Frontend — React 19 + TypeScript (Arabic RTL / Fluent)"]
        Chats["واجهة الشات البسيطة + Instinct Card\n(Pagination + مزامنة فورية + تلخيص يدوي)"]
        Prompts["إدارة System Prompts\n(تخصيص لكل عميل أو افتراضي)"]
        Settings["الإعدادات وربط QR + الموديلات"]
        Alerts["FluentAlert (SweetAlert2)"]
    end

    subgraph IPC["Tauri v2 IPC Bridge (Commands & Events)"]
        Cmds["Thin Controllers\n(src-tauri/src/commands)"]
    end

    subgraph Core["Rust Core Services (Non-Blocking Tokio)"]
        Sync["SyncService\n(Transactional Contacts & History Sync)"]
        Filter["FilterService\n(Groups / Allow-Deny / Anti-Loop)"]
        Debounce["DebounceAggregatorService\n(Per-Contact Batch Window)"]
        AI["AiOrchestratorService\n(Unified AiProvider Trait)"]
        Approval["ApprovalService\n(Atomic State Machine + On-Demand Draft)"]
        Parser["WaCommandParser\n(Owner Quick-Reply Parser)"]
        Limiter["RateLimiter (governor)\n(Anti-Ban + Typing Jitter)"]
    end

    subgraph Infra["Infrastructure & Security"]
        Repo["SQLite Repositories\n(sqlx WAL + Batch Transactions + Pagination)"]
        Keyring["Windows Credential Manager\n(keyring API Secrets)"]
        Logs["Structured Tracing\n(Rotating Audit Logs + stderr capture)"]
    end

    subgraph Sidecar["Isolated Go Sidecar (wa-bridge)"]
        WM["whatsmeow Engine\n(HistorySync / Contacts / LID→PN Resolver / Ephemeral Unwrap)"]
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

## 2. آلية المزامنة التلقائية وحل معرفات `@lid` (Auto-Connect & Sync Pipeline)

1. **إعادة الاتصال التلقائي عند التشغيل (Auto-Connect):** عند فتح البرنامج، يتحقق `SidecarManager::has_saved_session()` من وجود جلسة محفوظة في `wa_session.db` ويبدأ الاتصال بواتساب تلقائياً في الخلفية بدون طلب مسح QR مرة أخرى.
2. **مزامنة السجل وجهات الاتصال تلقائياً:**
   - فور استلام `*events.HistorySync` من واتساب، يفك `wa-bridge` المحادثات والرسائل التاريخية (بما فيها الرسائل المختفية `EphemeralMessage` والمعدّلة والوسائط)، ويرسلها على دفعات إلى `SyncService::ingest_history` ليتم حفظها داخل Transaction واحد في SQLite بدون تفعيل الذكاء الاصطناعي على الرسائل القديمة.
   - فور `*events.Connected` و `*events.OfflineSyncCompleted` (أو عند الضغط على زر **«مزامنة»** يدوياً عبر `wa_sync_now`), يقرأ `wa-bridge` كافة جهات الاتصال (`ContactStore.GetAllContacts`) والمجموعات (`GetJoinedGroups`) ويحدّث جدول `contacts` بأسماء جهات الاتصال وأرقامها.
3. **حل معرفات `@lid` الحديثة (`LID -> Phone Number`):**
   - يحوّل `resolveChatJID` معرفات `@lid` إلى أرقام الهواتف الحقيقية `@s.whatsapp.net` عبر `SenderAlt`/`RecipientAlt` أو `cli.Store.LIDs.GetPNForLID`، حتى لا تُفقد أي رسالة واردة من حسابات واتساب الحديثة.
4. **فصل الحفظ والمزامنة عن فلترة الذكاء الاصطناعي:**
   - **كل الرسائل الصالحة** (الواردة `IN` والصادرة من هاتفك `OUT`) تُحفظ دائماً في `contacts` و `messages` لتبقى المحادثة متطابقة 100% مع واتساب.
   - **فلترة الذكاء الاصطناعي (`FilterService`)** تتحكم فقط في تشغيل التلخيص التلقائي والرد المقترح (تجاهل رسائلك `from_me`، الجروبات عند تفعيل التجاهل، القائمة السوداء، وسياسة القائمة البيضاء).

---

## 3. تسلسل عملية التلخيص والموافقة الهجينة (End-to-End Sequence)

```mermaid
sequenceDiagram
    autonumber
    participant C as عميل واتساب (Customer)
    participant S as Go Sidecar (whatsmeow)
    participant R as Rust Core (Sync + Filter + Debounce)
    participant AI as AI Provider (Gemini/OpenAI/DeepSeek)
    participant DB as SQLite (WAL)
    participant O as رقمك الهدف (Owner WhatsApp)
    participant UI as واجهة البرنامج (React + Fluent)

    C->>S: إرسال رسالة (أو عدة رسائل متتالية)
    S->>S: فك Ephemeral/ViewOnce + حل LID→PN + جلب الاسم
    S->>R: JSON-RPC Event: incoming_message
    R->>DB: حفظ الرسالة دائماً في messages وتحديث last_message_at
    R-->>UI: Tauri Event (message:received) — تحديث فوري للشات
    R->>R: FilterService (تجاهل الجروبات/البلوك/رسائل البوت من الذكاء فقط)
    R->>R: تجميع الرسائل خلال نافذة Debounce (مثلاً 12 ثانية)
    R->>DB: قراءة آخر سياق المحادثة + System Prompt الفعّال (المخصص أو الافتراضي)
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
        R->>R: التحقق من عدم كونه صدى للملخص + مطابقة quoted_msg_id مع #A104
    end

    R->>DB: Atomic Lock: UPDATE status='SENDING' WHERE status='PENDING'
    R->>R: RateLimiter + تأخير بشري طبيعي (1.4–3.2 ثانية)
    R->>S: send_typing ثم send_message إلى العميل
    S->>C: إرسال الرد المعتمد
    R->>DB: تحديث الحالة إلى SENT + حفظ الرسالة الصادرة وتحديث last_message_at
    R-->>UI: Tauri Event (approval:updated) + تحديث فوري للواجهة
```

---

## 4. عقد التواصل مع Go Sidecar (`stdio` JSON-RPC 2.0)

يُدار `wa-bridge.exe` كعملية فرعية معزولة (بدون أي منافذ شبكة مفتوحة). كل رسالة سطر JSON واحد ينتهي بـ `\n`:

### أوامر Rust → Sidecar
```json
{"jsonrpc":"2.0","id":"req-1","method":"connect","params":{"session_db_path":"C:/Users/.../wa_session.db"}}
{"jsonrpc":"2.0","id":"req-2","method":"sync_contacts","params":{}}
{"jsonrpc":"2.0","id":"req-3","method":"send_typing","params":{"jid":"201012345678@s.whatsapp.net","state":"composing"}}
{"jsonrpc":"2.0","id":"req-4","method":"send_message","params":{"jid":"201012345678@s.whatsapp.net","text":"أهلاً بك!","quoted_msg_id":null}}
```

### أحداث Sidecar → Rust
```json
{"jsonrpc":"2.0","method":"event:qr_code","params":{"qr_data":"2@...","expires_in_sec":60}}
{"jsonrpc":"2.0","method":"event:connected","params":{"self_jid":"201099999999@s.whatsapp.net","push_name":"Salama"}}
{"jsonrpc":"2.0","method":"event:sync_status","params":{"state":"syncing","synced_chats":0,"synced_messages":0}}
{"jsonrpc":"2.0","method":"event:contacts_sync","params":{"contacts":[{"jid":"201012345678@s.whatsapp.net","display_name":"أحمد محمد","is_group":false,"last_message_at":0}],"is_final":true}}
{"jsonrpc":"2.0","method":"event:history_sync","params":{"conversations":[...],"messages":[...],"is_final":true}}
{"jsonrpc":"2.0","method":"event:incoming_message","params":{"wa_msg_id":"3EB0...","sender_jid":"201012345678@s.whatsapp.net","sender_name":"أحمد محمد","is_group":false,"from_me":false,"text":"بكام الباقة؟","quoted_msg_id":null,"timestamp":1798660000}}
```
