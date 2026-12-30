use super::prompt_builder::{
    build_clarify_system_instruction, build_clarify_user_prompt, build_draft_system_instruction,
    build_draft_user_prompt, parse_draft_json,
};
use super::{AiClarifyRequest, AiDraftRequest, AiDraftResponse, AiProvider};
use crate::models::AppError;
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;

const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";

/// Shared OpenAI-compatible Chat Completions adapter (used by OpenAI ChatGPT and DeepSeek).
pub struct OpenAiCompatibleClient {
    http: reqwest::Client,
    api_key: String,
    model: String,
    base_url: String,
    label: &'static str,
}

impl OpenAiCompatibleClient {
    pub fn new(
        http: reqwest::Client,
        api_key: String,
        model: String,
        base_url: String,
        label: &'static str,
    ) -> Self {
        Self {
            http,
            api_key,
            model,
            base_url,
            label,
        }
    }

    pub async fn chat(
        &self,
        system_text: &str,
        user_text: &str,
        json_mode: bool,
    ) -> Result<String, AppError> {
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let mut payload = json!({
            "model": self.model,
            "temperature": 0.4,
            "messages": [
                { "role": "system", "content": system_text },
                { "role": "user", "content": user_text }
            ]
        });
        if json_mode {
            payload["response_format"] = json!({ "type": "json_object" });
        }

        let resp = self
            .http
            .post(&url)
            .bearer_auth(&self.api_key)
            .json(&payload)
            .send()
            .await
            .map_err(|e| AppError::AiProvider(format!("{}: {e}", self.label)))?;

        if resp.status().as_u16() == 429 {
            return Err(AppError::RateLimited);
        }
        if !resp.status().is_success() {
            let code = resp.status().as_u16();
            return Err(AppError::AiProvider(format!("{} HTTP {code}", self.label)));
        }

        let parsed: ChatCompletionResponse = resp
            .json()
            .await
            .map_err(|_| AppError::AiProvider(format!("تعذّر قراءة استجابة {}", self.label)))?;

        parsed
            .choices
            .into_iter()
            .next()
            .map(|c| c.message.content)
            .ok_or_else(|| AppError::AiProvider(format!("استجابة {} فارغة", self.label)))
    }
}

pub struct OpenAiAdapter {
    inner: OpenAiCompatibleClient,
}

impl OpenAiAdapter {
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
            inner: OpenAiCompatibleClient::new(http, api_key, model, base_url, "OpenAI"),
        }
    }
}

#[async_trait]
impl AiProvider for OpenAiAdapter {
    async fn summarize_and_draft(&self, req: &AiDraftRequest) -> Result<AiDraftResponse, AppError> {
        let text = self
            .inner
            .chat(
                &build_draft_system_instruction(req),
                &build_draft_user_prompt(req),
                true,
            )
            .await?;
        parse_draft_json(&text)
    }

    async fn clarify_message(&self, req: &AiClarifyRequest) -> Result<String, AppError> {
        self.inner
            .chat(
                &build_clarify_system_instruction(),
                &build_clarify_user_prompt(req),
                false,
            )
            .await
    }
}

#[derive(Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatMsg,
}

#[derive(Deserialize)]
struct ChatMsg {
    content: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn test_openai_summarize_and_draft_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "choices": [{
                    "message": {
                        "content": "{\"summary_ar\":\"طلب حجز\",\"suggested_reply\":\"تحت أمرك للحجز!\",\"intent\":\"حجز\"}"
                    }
                }]
            })))
            .mount(&server)
            .await;

        let adapter = OpenAiAdapter::with_base_url(
            reqwest::Client::new(),
            "sk-test".into(),
            "gpt-4o-mini".into(),
            server.uri(),
        );
        let out = adapter
            .summarize_and_draft(&AiDraftRequest {
                system_prompt: "سريع".into(),
                tone: "ودود".into(),
                contact_name: "منى".into(),
                recent_context: vec![],
                customer_batch: "عايزة أحجز".into(),
                extra_instruction: None,
            })
            .await
            .unwrap();
        assert_eq!(out.summary_ar, "طلب حجز");
        assert_eq!(out.intent, "حجز");
    }
}
