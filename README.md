# whatsapp-web-salama (سلامة واتساب)

تطبيق سطح مكتب خفيف لأتمتة واتساب على Windows 11 مبني بـ **Rust + Tauri v2 + React 19 + Go (`whatsmeow`) + SQLite (WAL) + Microsoft Fluent Icons + IBM Plex Sans Arabic + SweetAlert2**.

## المميزات الأساسية
- **واجهة بسيطة شبيهة بواتساب (Arabic RTL / Dark & Light):** صور البروفايل التلقائية، الوصف (About/Bio)، حالة الاتصال والكتابة، علامات الاستلام والقراءة (✓ / ✓✓ / ✓✓ زرقاء)، الرد باقتباس، ومزامنة سجل الشاتات القديمة.
- **مراقبة الشاتات والتلخيص بالذكاء الاصطناعي:** يدعم **Google Gemini** و **OpenAI ChatGPT** و **DeepSeek** (مع حفظ المفاتيح مشفّرة في Windows Credential Manager) وإرسال الملخص + اسم ورقم العميل + الرد المقترح إلى رقم واتساب تختاره.
- **الردود المقترحة بـ System Prompts مع موافقة إلزامية (Instinct-style):** لا يُرسل أي رد آلي بدون موافقتك سواء من واجهة التطبيق (مع تأكيد SweetAlert2 + أزرار «توضيح أكتر» و«إعادة صياغة» و«تعديل» و«رفض») أو عبر الرد السريع من واتساب (`موافق` / `1` / `رفض` / `2` / `تعديل: ...`).

## هيكل المشروع
- `src/` — واجهة React 19 + TypeScript + Tailwind CSS v4 + TanStack Query + Zustand + SweetAlert2
- `src-tauri/` — نواة Rust (Tauri v2، SQLite WAL مع Migrations و Pagination، خدمات AI والـ Debounce والـ Rate Limiting)
- `wa-bridge/` — جسر واتساب المعزول بلغة Go (`whatsmeow` + `modernc.org/sqlite` بدون CGO) يتواصل مع Rust عبر `stdio` NDJSON-RPC
- `docs/` — التصميم المعماري، مخطط قاعدة البيانات، ونظام التصميم ([docs/README.md](docs/README.md))

## المتطلبات للتشغيل (للمطورين)
- **Node.js** + **pnpm** (`npm i -g pnpm`)
- **Rust** (`rustup` / `cargo`)
- **Go 1.23+** (لبناء جسر واتساب `wa-bridge` بدون الحاجة لـ CGO/MinGW)

## خطوات التشغيل السريعة (Windows)

### 1. بناء جسر واتساب (`wa-bridge`)
```powershell
cd wa-bridge
go build -ldflags="-s -w" -o "..\src-tauri\binaries\wa-bridge-x86_64-pc-windows-msvc.exe" .\cmd\wa-bridge
cd ..
```

### 2. تثبيت حزم الواجهة وتشغيل التطبيق في وضع التطوير
```powershell
pnpm install
pnpm tauri dev
```
*(في Windows PowerShell إذا كانت سياسة السكربتات مفعّلة، استخدم `pnpm.cmd install` و `pnpm.cmd tauri dev`.)*

### 3. تشغيل الاختبارات
```powershell
# اختبارات React
pnpm test

# اختبارات Rust
cargo test --manifest-path src-tauri/Cargo.toml

# اختبارات Go Sidecar
cd wa-bridge && go test -v ./...
```
