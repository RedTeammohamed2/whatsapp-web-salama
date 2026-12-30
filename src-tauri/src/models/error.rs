use serde::Serialize;
use thiserror::Error;

/// Sanitized application error returned across Tauri IPC boundaries.
/// Never exposes raw stack traces, internal SQL strings, or secret values to the client.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("خطأ في قاعدة البيانات")]
    Database(#[from] sqlx::Error),

    #[error("خطأ في ترحيل قاعدة البيانات")]
    Migration(#[from] sqlx::migrate::MigrateError),

    #[error("بيانات الإدخال غير صالحة: {0}")]
    Validation(String),

    #[error("العنصر المطلوب غير موجود")]
    NotFound(String),

    #[error("تعذّر تنفيذ الإجراء بسبب تعارض في الحالة: {0}")]
    Conflict(String),

    #[error("مفتاح API غير مضبوط للمزوّد المحدد")]
    MissingSecret(String),

    #[error("خطأ في خزنة مفاتيح النظام")]
    Keyring(String),

    #[error("خطأ في الاتصال بمزوّد الذكاء الاصطناعي: {0}")]
    AiProvider(String),

    #[error("تم تجاوز حد الطلبات المؤقت، حاول مرة أخرى بعد قليل")]
    RateLimited,

    #[error("واتساب غير متصل حالياً")]
    WhatsAppDisconnected,

    #[error("خطأ في جسر واتساب: {0}")]
    Sidecar(String),

    #[error("خطأ غير متوقع")]
    Internal(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Database(_) | AppError::Migration(_) => "DB_ERROR",
            AppError::Validation(_) => "VALIDATION_ERROR",
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::Conflict(_) => "CONFLICT",
            AppError::MissingSecret(_) => "MISSING_SECRET",
            AppError::Keyring(_) => "KEYRING_ERROR",
            AppError::AiProvider(_) => "AI_PROVIDER_ERROR",
            AppError::RateLimited => "RATE_LIMITED",
            AppError::WhatsAppDisconnected => "WA_DISCONNECTED",
            AppError::Sidecar(_) => "SIDECAR_ERROR",
            AppError::Internal(_) => "INTERNAL_ERROR",
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SerializedError<'a> {
    code: &'a str,
    message: String,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        tracing::debug!(code = self.code(), error = %self, "returning sanitized error to UI");
        SerializedError {
            code: self.code(),
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}
