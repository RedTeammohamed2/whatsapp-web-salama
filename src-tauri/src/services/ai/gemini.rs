use super::prompt_builder::{
    build_clarify_system_instruction, build_clarify_user_prompt, build_draft_system_instruction,
    build_draft_user_prompt, parse_draft_json,
};
use super::{AiClarifyRequest, AiDraftRequest, AiDraftResponse, AiProvider};
use crate::models::AppError;
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;

const DEFAULT_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";

pub struct GeminiAdapter {
    http: reqwest::Client,
    api_key: String,
    model: String,
    base_url: String,
}

impl GeminiAdapter {
    pub fn new(http: reqwest::Client, api_key: String, model: String) -> Self {
        Self::with_base_url(http, api_key, model, DEFAULT_BASE_URL.to_string())
    }

    pub fn with_base_url(
        http: reqwest::Client,
        api_key: String,
        model: String,
        base_url: String,
    ) -> Self {
        Self {
            http,
            api_key,
            model,
            base_url,
        }
    }

    async fn generate(&self, system_text: &str, user_text: &str, json_mode: bool) -> Result<String, AppError> {
        let url = format!(
            "{}/models/{}:generateContent?key={}",
            self.base_url.trim_end_matches('/'),
            self.model,
            self.api_key
        );

        let mut generation_config = json!({ "temperature": 0.4 });
        if json_mode {
            generation_config["responseMimeType"] = json!("application/json");
        }

        let body = json!({
            "system_instruction": { "parts": [{ "text": system_text }] },
            "contents": [{ "role": "user", "parts": [{ "text": user_text }] }],
            "generationConfig": generation_config
        });

        let resp = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::AiProvider(format!("Gemini: {e}")))?;

        if resp.status().as_u16() == 429 {
            return Err(AppError::RateLimited);
        }
        if !resp.status().is_success() {
            let code = resp.status().as_u16();
            return Err(AppError::AiProvider(format!("Gemini HTTP {code}")));
        }

        let parsed: GeminiResponse = resp
            .json()
            .await
            .map_err(|_| AppError::AiProvider("تعذّر قراءة استجابة Gemini".to_string()))?;

        parsed
            .candidates
            .and_then(|mut c| c.pop())
            .and_then(|c| c.content.parts.into_iter().next())
            .and_then(|p| p.text)
            .ok_or_else(|| AppError::AiProvider("استجابة Gemini فارغة".to_string()))
    }
}

#[async_trait]
impl AiProvider for GeminiAdapter {
    async fn summarize_and_draft(&self, req: &AiDraftRequest) -> Result<AiDraftResponse, AppError> {
        let sys = build_draft_system_instruction(req);
        let usr = build_draft_user_prompt(req);
        let text = self.generate(&sys, &usr, true).await?;
        parse_draft_json(&text)
    }

    async fn clarify_message(&self, req: &AiClarifyRequest) -> Result<String, AppError> {
        let sys = build_clarify_system_instruction();
        let usr = build_clarify_user_prompt(req);
        self.generate(&sys, &usr, false).await
    }
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<GeminiCandidate>>,
}

#[derive(Deserialize)]
struct GeminiCandidate {
    content: GeminiContent,
}

#[derive(Deserialize)]
struct GeminiContent {
    parts: Vec<GeminiPart>,
}

#[derive(Deserialize)]
struct GeminiPart {
    text: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn test_gemini_summarize_and_draft_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path_regex(r"/models/.*:generateContent"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "candidates": [{
                    "content": {
                        "parts": [{
                            "text": "{\"summary_ar\":\"العميل يسأل عن السعر\",\"suggested_reply\":\"أهلاً بك! السعر يبدأ من 500 جنيه.\",\"intent\":\"استفسار سعر\"}"
                        }]
                    }
                }]
            })))
            .mount(&server)
            .await;

        let adapter = GeminiAdapter::with_base_url(
            reqwest::Client::new(),
            "fake-key".into(),
            "gemini-2.5-flash".into(),
            server.uri(),
        );
        let out = adapter
            .summarize_and_draft(&AiDraftRequest {
                system_prompt: "رد بود".into(),
                tone: "احترافي".into(),
                contact_name: "أحمد".into(),
                recent_context: vec![],
                customer_batch: "بكام؟".into(),
                extra_instruction: None,
            })
            .await
            .unwrap();
        assert_eq!(out.summary_ar, "العميل يسأل عن السعر");
        assert_eq!(out.intent, "استفسار سعر");
    }

    #[tokio::test]
    async fn test_gemini_handles_429_rate_limit() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(429))
            .mount(&server)
            .await;

        let adapter = GeminiAdapter::with_base_url(
            reqwest::Client::new(),
            "fake-key".into(),
            "gemini-2.5-flash".into(),
            server.uri(),
        );
        let err = adapter
            .clarify_message(&AiClarifyRequest {
                contact_name: "أحمد".into(),
                source_preview: "بكام؟".into(),
                summary_text: "سؤال".into(),
                recent_context: vec![],
            })
            .await
            .unwrap_err();
        assert!(matches!(err, AppError::RateLimited));
    }
}
