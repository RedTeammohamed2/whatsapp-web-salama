# Salama WA — توثيق برنامج أتمتة واتساب الذكي (Documentation Hub)

مرحباً بك في التوثيق المعماري والتقني الرسمي لتطبيق **Salama WA** — تطبيق ديسكتوب خفيف الوزن وعالي الأداء لأتمتة مراقبة محادثات واتساب، وتلخيصها بالذكاء الاصطناعي وإرسال الملخص لرقم مخصص، وتجهيز ردود تلقائية مرتبطة بـ `System Prompt` مخصص مع نظام موافقة بشري (Human-in-the-Loop) بنمط **Instinct** (من التطبيق أو عبر أوامر واتساب السريعة).

---

## فهرس التوثيق (Documentation Index)

| المستند | الوصف | المسار |
| :--- | :--- | :--- |
| **المواصفة المعمارية الشاملة (Master Spec)** | المرجع الأساسي المعتمد للتصميم، الستاك التقني، حدود الوحدات، تدفقات البيانات، الأمان، وخطط الاختبار | [2026-12-30-whatsapp-automation-design.md](./superpowers/specs/2026-12-30-whatsapp-automation-design.md) |
| **خطة التنفيذ التفصيلية (Implementation Plan)** | 12 مهمة مقسّمة خطوة بخطوة بـ TDD (Rust + Go Sidecar + React + SQLite) جاهزة للتنفيذ المباشر | [2026-12-30-salama-wa-implementation-plan.md](./superpowers/plans/2026-12-30-salama-wa-implementation-plan.md) |
| **المعمارية وتدفقات النظام (Architecture & Flows)** | المخططات البصرية (Mermaid)، فصل الطبقات، بروتوكول `stdio JSON-RPC` مع Go Sidecar، وآلة الحالات | [system-architecture.md](./architecture/system-architecture.md) |
| **تصميم قاعدة البيانات والـ Pagination** | مخطط SQLite الكامل (`WAL`)، الـ DDL، الفهارس المركبة، وأنماط استعلامات الترقيم (Pagination) | [database-schema.md](./architecture/database-schema.md) |
| **نظام التصميم والواجهة (UI/UX Design System)** | دليل الواجهة العربية RTL، توكنز Windows 11 Fluent (Dark/Light)، خط IBM Plex، أيقونات Microsoft Fluent، و SweetAlert2 | [design-system.md](./ui-ux/design-system.md) |

---

## المعاينة البصرية للواجهة (UI/UX Mockups — Nano Banana)

- **الواجهة الرئيسية البسيطة — شات واتساب + بطاقة Instinct (الوضع الداكن):** [ui-ux-whatsapp-instinct-dark.jpg](./ui-ux/ui-ux-whatsapp-instinct-dark.jpg)
- **الواجهة الرئيسية البسيطة — شات واتساب + بطاقة Instinct (الوضع الفاتح):** [ui-ux-whatsapp-instinct-light.jpg](./ui-ux/ui-ux-whatsapp-instinct-light.jpg)
- **حوار تأكيد الإرسال عبر SweetAlert2 (Fluent RTL):** [ui-ux-sweetalert2-confirmation.jpg](./ui-ux/ui-ux-sweetalert2-confirmation.jpg)

---

## ملخص التقنيات المعتمدة (Tech Stack Overview)

- **Desktop & Core Backend:** Rust + Tauri v2 (`tokio`, `sqlx`, `reqwest`, `keyring`, `governor`, `tracing`)
- **WhatsApp Transport Engine:** Go Sidecar خفيف (`whatsmeow`) عبر `stdin/stdout` JSON-RPC (بدون فتح أي Ports محلية)
- **Frontend:** React 19 + TypeScript + Vite + Tailwind CSS v4 (RTL Logical Properties)
- **Design System & Typography:** Windows 11 Fluent (Dark / Light) + Microsoft Fluent UI Icons (`@fluentui/react-icons`) + `IBM Plex Sans Arabic`
- **Data & UX Libraries:** SQLite (`WAL` + Indexed Pagination) + TanStack Query + Zustand + Zod + SweetAlert2
- **AI Providers (Pluggable Trait):** Google Gemini API / OpenAI ChatGPT API / DeepSeek API
