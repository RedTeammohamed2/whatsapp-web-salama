use crate::models::{AppError, PromptTestResult, SavePromptRequest, SystemPrompt};
use crate::services::ai::AiDraftRequest;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_prompts(state: State<'_, AppState>) -> Result<Vec<SystemPrompt>, AppError> {
    state.approval_service.prompts.list_all().await
}

#[tauri::command]
pub async fn save_prompt(
    state: State<'_, AppState>,
    req: SavePromptRequest,
) -> Result<SystemPrompt, AppError> {
    if req.title.trim().is_empty() || req.prompt_body.trim().is_empty() {
        return Err(AppError::Validation(
            "عنوان القالب ونص الـ System Prompt مطلوبان".to_string(),
        ));
    }
    state.approval_service.prompts.upsert(&req).await
}

#[tauri::command]
pub async fn set_default_prompt(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.approval_service.prompts.set_default(id).await
}

#[tauri::command]
pub async fn delete_prompt(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.approval_service.prompts.delete(id).await
}

#[tauri::command]
pub async fn test_prompt(
    state: State<'_, AppState>,
    prompt_body: String,
    tone: String,
    sample_message: String,
) -> Result<PromptTestResult, AppError> {
    if prompt_body.trim().is_empty() || sample_message.trim().is_empty() {
        return Err(AppError::Validation("أدخل نص القالب والرسالة التجريبية".to_string()));
    }
    let settings = state.approval_service.settings.get_all().await?;
    let (_, _, resp) = state
        .approval_service
        .ai
        .summarize_and_draft(
            &settings,
            &AiDraftRequest {
                system_prompt: prompt_body,
                tone,
                contact_name: "عميل تجريبي".to_string(),
                recent_context: vec![],
                customer_batch: sample_message,
                extra_instruction: None,
            },
        )
        .await?;

    Ok(PromptTestResult {
        summary_text: resp.summary_ar,
        suggested_reply: resp.suggested_reply,
        intent: resp.intent,
    })
}
