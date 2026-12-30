pub mod deepseek;
pub mod gemini;
pub mod openai;
pub mod prompt_builder;

use crate::models::{AiProviderKind, AppError, AppSettings};
use crate::services::secrets_service::SecretsService;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct AiDraftRequest {
    pub system_prompt: String,
    pub tone: String,
    pub contact_name: String,
    pub recent_context: Vec<String>,
    pub customer_batch: String,
    pub extra_instruction: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiDraftResponse {
    pub summary_ar: String,
    pub suggested_reply: String,
    #[serde(default = "default_intent")]
    pub intent: String,
}

fn default_intent() -> String {
    "استفسار عام".to_string()
}

#[derive(Debug, Clone)]
pub struct AiClarifyRequest {
    pub contact_name: String,
    pub source_preview: String,
    pub summary_text: String,
    pub recent_context: Vec<String>,
}

#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn summarize_and_draft(&self, req: &AiDraftRequest) -> Result<AiDraftResponse, AppError>;
    async fn clarify_message(&self, req: &AiClarifyRequest) -> Result<String, AppError>;
}

pub fn build_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .expect("reqwest client build")
}

/// Orchestrates AI requests across Gemini, OpenAI ChatGPT, and DeepSeek using Keyring credentials.
#[derive(Clone)]
pub struct AiOrchestratorService {
    http: reqwest::Client,
    secrets: SecretsService,
}

impl AiOrchestratorService {
    pub fn new(secrets: SecretsService) -> Self {
        Self {
            http: build_http_client(),
            secrets,
        }
    }

    pub fn resolve_provider(
        &self,
        settings: &AppSettings,
    ) -> Result<(AiProviderKind, String, Box<dyn AiProvider>), AppError> {
        let kind = AiProviderKind::from_str(&settings.ai_provider)
            .map_err(|_| AppError::Validation("مزوّد الذكاء الاصطناعي غير مدعوم".to_string()))?;
        let api_key = self.secrets.get_api_key(kind)?;

        match kind {
            AiProviderKind::Gemini => {
                let model = settings.gemini_model.trim().to_string();
                Ok((
                    kind,
                    model.clone(),
                    Box::new(gemini::GeminiAdapter::new(self.http.clone(), api_key, model)),
                ))
            }
            AiProviderKind::Openai => {
                let model = settings.openai_model.trim().to_string();
                Ok((
                    kind,
                    model.clone(),
                    Box::new(openai::OpenAiAdapter::new(self.http.clone(), api_key, model)),
                ))
            }
            AiProviderKind::Deepseek => {
                let model = settings.deepseek_model.trim().to_string();
                Ok((
                    kind,
                    model.clone(),
                    Box::new(deepseek::DeepSeekAdapter::new(self.http.clone(), api_key, model)),
                ))
            }
        }
    }

    pub async fn summarize_and_draft(
        &self,
        settings: &AppSettings,
        req: &AiDraftRequest,
    ) -> Result<(AiProviderKind, String, AiDraftResponse), AppError> {
        let (kind, model, adapter) = self.resolve_provider(settings)?;
        let resp = retry_ai(|| adapter.summarize_and_draft(req)).await?;
        Ok((kind, model, resp))
    }

    pub async fn clarify_message(
        &self,
        settings: &AppSettings,
        req: &AiClarifyRequest,
    ) -> Result<String, AppError> {
        let (_kind, _model, adapter) = self.resolve_provider(settings)?;
        retry_ai(|| adapter.clarify_message(req)).await
    }
}

async fn retry_ai<T, F, Fut>(mut op: F) -> Result<T, AppError>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, AppError>>,
{
    let mut last_err = None;
    for attempt in 0..3 {
        match op().await {
            Ok(val) => return Ok(val),
            Err(AppError::RateLimited) | Err(AppError::AiProvider(_)) if attempt < 2 => {
                let wait_ms = 400_u64 * (1 << attempt);
                tokio::time::sleep(Duration::from_millis(wait_ms)).await;
                last_err = Some(AppError::AiProvider("إعادة المحاولة فشلت".to_string()));
            }
            Err(err) => return Err(err),
        }
    }
    Err(last_err.unwrap_or_else(|| AppError::AiProvider("تعذّر الحصول على رد".to_string())))
}
