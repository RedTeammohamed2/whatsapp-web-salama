use super::openai::OpenAiCompatibleClient;
use super::prompt_builder::{
    build_clarify_system_instruction, build_clarify_user_prompt, build_draft_system_instruction,
    build_draft_user_prompt, parse_draft_json,
};
use super::{AiClarifyRequest, AiDraftRequest, AiDraftResponse, AiProvider};
use crate::models::AppError;
use async_trait::async_trait;

const DEFAULT_BASE_URL: &str = "https://api.deepseek.com/v1";

pub struct DeepSeekAdapter {
    inner: OpenAiCompatibleClient,
}

impl DeepSeekAdapter {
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
            inner: OpenAiCompatibleClient::new(http, api_key, model, base_url, "DeepSeek"),
        }
    }
}

#[async_trait]
impl AiProvider for DeepSeekAdapter {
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn test_deepseek_parses_fenced_json() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "choices": [{
                    "message": {
                        "content": "```json\n{\"summary_ar\":\"مشكلة دفع\",\"suggested_reply\":\"نعتذر ونراجع الدفع فوراً.\",\"intent\":\"دعم\"}\n```"
                    }
                }]
            })))
            .mount(&server)
            .await;

        let adapter = DeepSeekAdapter::with_base_url(
            reqwest::Client::new(),
            "ds-test".into(),
            "deepseek-chat".into(),
            server.uri(),
        );
        let out = adapter
            .summarize_and_draft(&AiDraftRequest {
                system_prompt: "دعم".into(),
                tone: "هادي".into(),
                contact_name: "سعيد".into(),
                recent_context: vec![],
                customer_batch: "الدفع فشل".into(),
                extra_instruction: None,
            })
            .await
            .unwrap();
        assert_eq!(out.summary_ar, "مشكلة دفع");
    }
}
