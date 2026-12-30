use crate::models::{AppError, ApprovalItemView, ApprovedVia, LogLevel, SystemNotice};
use crate::repositories::approval_repo::NewApproval;
use crate::repositories::{
    ApprovalRepo, AuditLogRepo, ContactRepo, MessageRepo, PromptRepo, SettingsRepo,
};
use crate::services::ai::{AiClarifyRequest, AiDraftRequest, AiOrchestratorService};
use crate::services::debounce_service::DebouncedBatch;
use crate::services::rate_limiter::OutboundRateLimiter;
use crate::services::sidecar_manager::SidecarManager;
use crate::services::wa_command_parser::{parse_owner_command, OwnerAction};
use crate::utils::{e164_to_jid, generate_short_code};
use chrono::Utc;
use tauri::{AppHandle, Emitter};
use tauri_plugin_notification::NotificationExt;

/// Formats the Arabic WhatsApp summary forwarded to the owner's selected target phone.
pub fn format_summary_message(
    short_code: &str,
    contact_name: &str,
    contact_phone: &str,
    summary_text: &str,
    suggested_reply: &str,
) -> String {
    let display = if contact_name.trim().is_empty() {
        contact_phone
    } else {
        contact_name
    };
    format!(
        "📩 رسالة جديدة ({short_code})\n\
         👤 من: {display}\n\
         📱 الرقم: {contact_phone}\n\n\
         📝 الملخص:\n{summary_text}\n\n\
         💬 الرد المقترح:\n{suggested_reply}\n\n\
         — رد على هذه الرسالة بـ:\n\
         1️⃣ «موافق» أو «1» للإرسال\n\
         2️⃣ «رفض» أو «2» للتجاهل\n\
         ✏️ «تعديل: نص الرد» لإرسال رد معدّل"
    )
}

#[derive(Clone)]
pub struct ApprovalService {
    pub contacts: ContactRepo,
    pub messages: MessageRepo,
    pub approvals: ApprovalRepo,
    pub prompts: PromptRepo,
    pub settings: SettingsRepo,
    pub logs: AuditLogRepo,
    pub ai: AiOrchestratorService,
    pub sidecar: SidecarManager,
    pub rate_limiter: OutboundRateLimiter,
}

impl ApprovalService {
    /// Processes a debounced customer message batch:
    /// 1) Loads recent context & active System Prompt
    /// 2) Calls configured AI provider (Gemini / OpenAI / DeepSeek)
    /// 3) Stores PENDING approval item
    /// 4) Forwards summary to owner's target WhatsApp number (if configured & connected)
    /// 5) Emits Tauri event + native Windows notification
    pub async fn process_debounced_batch(
        &self,
        app: &AppHandle,
        batch: DebouncedBatch,
    ) -> Result<ApprovalItemView, AppError> {
        let settings = self.settings.get_all().await?;
        let contact = self
            .contacts
            .find_by_id(batch.contact_id)
            .await?
            .ok_or_else(|| AppError::NotFound("contact".to_string()))?;

        let prompt = self.prompts.get_effective_prompt(contact.id).await?;
        let (prompt_id, prompt_body, tone) = match prompt {
            Some(p) => (Some(p.id), p.prompt_body, p.tone),
            None => (
                None,
                "رد بلباقة واختصار باللغة العربية.".to_string(),
                "احترافي وودود".to_string(),
            ),
        };

        let recent_msgs = self.messages.recent_context_for_contact(contact.id, 8).await?;
        let recent_context: Vec<String> = recent_msgs
            .into_iter()
            .map(|m| {
                let who = if m.direction == "OUT" { "أنت" } else { "العميل" };
                format!("{who}: {}", m.body)
            })
            .collect();

        let contact_name = if !batch.contact_name.trim().is_empty() {
            batch.contact_name.clone()
        } else if !contact.display_name.trim().is_empty() {
            contact.display_name.clone()
        } else {
            contact.phone_e164.clone()
        };

        let (provider_kind, model, ai_resp) = match self
            .ai
            .summarize_and_draft(
                &settings,
                &AiDraftRequest {
                    system_prompt: prompt_body,
                    tone,
                    contact_name: contact_name.clone(),
                    recent_context,
                    customer_batch: batch.combined_text.clone(),
                    extra_instruction: None,
                },
            )
            .await
        {
            Ok(res) => res,
            Err(err) => {
                let msg = format!("فشل تلخيص رسالة {contact_name}: {err}");
                let _ = self
                    .logs
                    .insert(LogLevel::Error, "ai_orchestrator", &msg, None)
                    .await;
                let _ = app.emit("logs:updated", ());
                let _ = app.emit(
                    "system:notice",
                    SystemNotice {
                        level: "warning".to_string(),
                        message: msg,
                    },
                );
                return Err(err);
            }
        };

        let source_ids_json =
            serde_json::to_string(&batch.message_ids).unwrap_or_else(|_| "[]".to_string());

        // Retry short-code generation on the rare chance of a UNIQUE collision.
        let mut short_code = generate_short_code();
        let mut approval_id = None;
        let mut last_db_err: Option<AppError> = None;
        for _ in 0..5 {
            match self
                .approvals
                .create_pending(NewApproval {
                    short_code: &short_code,
                    contact_id: contact.id,
                    prompt_id,
                    ai_provider: provider_kind.as_str(),
                    ai_model: &model,
                    source_message_ids_json: &source_ids_json,
                    source_preview: &batch.combined_text,
                    summary_text: &ai_resp.summary_ar,
                    suggested_reply: &ai_resp.suggested_reply,
                })
                .await
            {
                Ok(id) => {
                    approval_id = Some(id);
                    break;
                }
                Err(err) => {
                    last_db_err = Some(err);
                    short_code = generate_short_code();
                }
            }
        }
        let approval_id = match approval_id {
            Some(id) => id,
            None => {
                return Err(last_db_err.unwrap_or_else(|| {
                    AppError::Conflict("تعذّر حفظ مسودة الموافقة".to_string())
                }));
            }
        };

        // Forward summary to owner's target WhatsApp number if configured.
        if !settings.target_summary_phone.trim().is_empty() {
            if let Ok(target_jid) = e164_to_jid(&settings.target_summary_phone) {
                let summary_msg = format_summary_message(
                    &short_code,
                    &contact_name,
                    &contact.phone_e164,
                    &ai_resp.summary_ar,
                    &ai_resp.suggested_reply,
                );
                self.rate_limiter.acquire_slot().await;
                match self
                    .sidecar
                    .send_message(&target_jid, &summary_msg, None)
                    .await
                {
                    Ok(wa_msg_id) => {
                        let _ = self
                            .approvals
                            .set_summary_wa_msg_id(approval_id, &wa_msg_id)
                            .await;
                    }
                    Err(err) => {
                        let warn_msg =
                            format!("تعذّر إرسال ملخص {short_code} لرقمك الهدف: {err}");
                        let _ = self
                            .logs
                            .insert(LogLevel::Warn, "summary_forward", &warn_msg, None)
                            .await;
                        let _ = app.emit("logs:updated", ());
                    }
                }
            }
        }

        let _ = self
            .logs
            .insert(
                LogLevel::Info,
                "approval",
                &format!("تم تجهيز ملخص ومسودة رد ({short_code}) للعميل {contact_name}"),
                None,
            )
            .await;

        let view = self
            .approvals
            .get_view_by_id(approval_id)
            .await?
            .ok_or_else(|| AppError::NotFound("approval_item".to_string()))?;

        let _ = app.emit("approval:created", &view);
        let _ = app.emit("logs:updated", ());
        let _ = app
            .notification()
            .builder()
            .title(format!("مسودة رد جديدة ({short_code})"))
            .body(format!("{contact_name}: {}", ai_resp.summary_ar))
            .show();

        Ok(view)
    }

    /// Manually triggers AI summarization + draft generation (+ summary forwarding)
    /// for any synced/existing chat using its most recent messages.
    pub async fn summarize_contact_now(
        &self,
        app: &AppHandle,
        contact_id: i64,
    ) -> Result<ApprovalItemView, AppError> {
        let contact = self
            .contacts
            .find_by_id(contact_id)
            .await?
            .ok_or_else(|| AppError::NotFound("contact".to_string()))?;

        let recent = self.messages.recent_context_for_contact(contact_id, 6).await?;
        if recent.is_empty() {
            return Err(AppError::Validation(
                "لا توجد رسائل مسجلة في هذه المحادثة لتلخيصها بعد.".to_string(),
            ));
        }

        let incoming: Vec<_> = recent.iter().filter(|m| m.direction == "IN").collect();
        let target_msgs: Vec<_> = if incoming.is_empty() {
            recent.iter().collect()
        } else {
            incoming.into_iter().rev().take(4).rev().collect()
        };

        let message_ids: Vec<i64> = target_msgs.iter().map(|m| m.id).collect();
        let combined_text = target_msgs
            .iter()
            .map(|m| m.body.as_str())
            .collect::<Vec<_>>()
            .join("\n");

        self.process_debounced_batch(
            app,
            DebouncedBatch {
                batch_id: uuid::Uuid::new_v4().to_string(),
                contact_id: contact.id,
                contact_jid: contact.jid,
                contact_name: contact.display_name,
                message_ids,
                combined_text,
            },
        )
        .await
    }

    /// Handles quick-reply approval/reject/edit commands received from the owner's WhatsApp target number.
    /// Returns `true` if the message was consumed as an owner command (or self-summary echo).
    pub async fn handle_owner_whatsapp_command(
        &self,
        app: &AppHandle,
        wa_msg_id: &str,
        text: &str,
        quoted_msg_id: Option<&str>,
    ) -> Result<bool, AppError> {
        // Strict anti-loop: ignore our own forwarded summary message echo.
        if self
            .approvals
            .find_by_summary_wa_msg_id(wa_msg_id)
            .await?
            .is_some()
        {
            return Ok(true);
        }

        let Some(cmd) = parse_owner_command(text, quoted_msg_id) else {
            return Ok(false);
        };

        let target = if let Some(ref qid) = cmd.quoted_msg_id {
            self.approvals.find_by_summary_wa_msg_id(qid).await?
        } else if let Some(ref code) = cmd.short_code {
            self.approvals.find_by_short_code(code).await?
        } else {
            None
        };

        let Some(info) = target else {
            return Ok(false);
        };

        match cmd.action {
            OwnerAction::Approve => {
                let _ = self
                    .approve_and_send(app, info.id, None, ApprovedVia::WhatsappCmd)
                    .await;
            }
            OwnerAction::EditAndApprove(edited) => {
                let _ = self
                    .approve_and_send(app, info.id, Some(edited), ApprovedVia::WhatsappCmd)
                    .await;
            }
            OwnerAction::Reject => {
                let _ = self
                    .reject(app, info.id, ApprovedVia::WhatsappCmd)
                    .await;
            }
        }
        Ok(true)
    }

    /// Atomically locks a PENDING approval item, applies rate-limiting + natural typing jitter, and sends via WhatsApp.
    pub async fn approve_and_send(
        &self,
        app: &AppHandle,
        id: i64,
        edited_reply: Option<String>,
        via: ApprovedVia,
    ) -> Result<ApprovalItemView, AppError> {
        let cleaned_edit = edited_reply
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let acquired = self
            .approvals
            .try_acquire_sending_lock(id, cleaned_edit.as_deref(), via.as_str())
            .await?;

        if !acquired {
            return Err(AppError::Conflict(
                "تمت معالجة هذا الطلب بالفعل (من الواجهة أو عبر واتساب)".to_string(),
            ));
        }

        self.dispatch_locked_send(app, id).await
    }

    pub async fn retry_failed(
        &self,
        app: &AppHandle,
        id: i64,
    ) -> Result<ApprovalItemView, AppError> {
        let acquired = self.approvals.try_retry_failed_lock(id).await?;
        if !acquired {
            return Err(AppError::Conflict("لا يمكن إعادة محاولة هذا الطلب".to_string()));
        }
        self.dispatch_locked_send(app, id).await
    }

    async fn dispatch_locked_send(
        &self,
        app: &AppHandle,
        id: i64,
    ) -> Result<ApprovalItemView, AppError> {
        let target = self
            .approvals
            .get_target_info(id)
            .await?
            .ok_or_else(|| AppError::NotFound("approval_item".to_string()))?;

        let final_text = target
            .final_reply
            .unwrap_or_else(|| target.suggested_reply.clone());

        self.rate_limiter.acquire_slot().await;
        let _ = self
            .sidecar
            .send_typing(&target.contact_jid, "composing")
            .await;
        tokio::time::sleep(OutboundRateLimiter::random_typing_delay()).await;

        match self
            .sidecar
            .send_message(&target.contact_jid, &final_text, None)
            .await
        {
            Ok(wa_msg_id) => {
                let _ = self.approvals.mark_sent(id).await;
                let now = Utc::now().timestamp();
                let _ = self
                    .messages
                    .insert_message(&wa_msg_id, target.contact_id, "OUT", &final_text, None, now)
                    .await;
                let _ = self
                    .contacts
                    .touch_last_message(target.contact_id, now)
                    .await;
                let _ = self
                    .logs
                    .insert(
                        LogLevel::Info,
                        "approval_send",
                        &format!(
                            "تم إرسال الرد المعتمد ({}) إلى {}",
                            target.short_code, target.contact_name
                        ),
                        None,
                    )
                    .await;
            }
            Err(err) => {
                let msg = err.to_string();
                let _ = self.approvals.mark_failed(id, &msg).await;
                let _ = self
                    .logs
                    .insert(
                        LogLevel::Error,
                        "approval_send",
                        &format!("فشل إرسال الرد ({}): {msg}", target.short_code),
                        None,
                    )
                    .await;
                if let Some(view) = self.approvals.get_view_by_id(id).await? {
                    let _ = app.emit("approval:updated", &view);
                }
                let _ = app.emit("logs:updated", ());
                return Err(err);
            }
        }

        let view = self
            .approvals
            .get_view_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("approval_item".to_string()))?;
        let _ = app.emit("approval:updated", &view);
        let _ = app.emit("logs:updated", ());
        Ok(view)
    }

    pub async fn reject(
        &self,
        app: &AppHandle,
        id: i64,
        via: ApprovedVia,
    ) -> Result<ApprovalItemView, AppError> {
        let updated = self.approvals.mark_rejected(id, via.as_str()).await?;
        if !updated {
            return Err(AppError::Conflict("تمت معالجة هذا الطلب بالفعل".to_string()));
        }
        let view = self
            .approvals
            .get_view_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("approval_item".to_string()))?;
        let _ = self
            .logs
            .insert(
                LogLevel::Info,
                "approval",
                &format!("تم رفض المسودة ({})", view.short_code),
                None,
            )
            .await;
        let _ = app.emit("approval:updated", &view);
        let _ = app.emit("logs:updated", ());
        Ok(view)
    }

    /// Asks the AI for deeper clarification about customer intent purely inside the owner's chat view.
    pub async fn clarify_item(&self, id: i64) -> Result<String, AppError> {
        let settings = self.settings.get_all().await?;
        let target = self
            .approvals
            .get_target_info(id)
            .await?
            .ok_or_else(|| AppError::NotFound("approval_item".to_string()))?;

        let recent_msgs = self
            .messages
            .recent_context_for_contact(target.contact_id, 8)
            .await?;
        let recent_context: Vec<String> = recent_msgs
            .into_iter()
            .map(|m| {
                let who = if m.direction == "OUT" { "أنت" } else { "العميل" };
                format!("{who}: {}", m.body)
            })
            .collect();

        self.ai
            .clarify_message(
                &settings,
                &AiClarifyRequest {
                    contact_name: target.contact_name,
                    source_preview: target.source_preview,
                    summary_text: target.summary_text,
                    recent_context,
                },
            )
            .await
    }

    /// Re-drafts an alternative reply for a PENDING approval item without sending anything to the customer.
    pub async fn regenerate_draft(
        &self,
        app: &AppHandle,
        id: i64,
        instruction: Option<String>,
    ) -> Result<ApprovalItemView, AppError> {
        let settings = self.settings.get_all().await?;
        let target = self
            .approvals
            .get_target_info(id)
            .await?
            .ok_or_else(|| AppError::NotFound("approval_item".to_string()))?;

        let prompt = self.prompts.get_effective_prompt(target.contact_id).await?;
        let (prompt_body, tone) = match prompt {
            Some(p) => (p.prompt_body, p.tone),
            None => (
                "رد بلباقة واختصار باللغة العربية.".to_string(),
                "احترافي وودود".to_string(),
            ),
        };

        let (_, _, ai_resp) = self
            .ai
            .summarize_and_draft(
                &settings,
                &AiDraftRequest {
                    system_prompt: prompt_body,
                    tone,
                    contact_name: target.contact_name,
                    recent_context: vec![],
                    customer_batch: target.source_preview,
                    extra_instruction: instruction,
                },
            )
            .await?;

        let updated = self
            .approvals
            .update_draft_reply(id, &ai_resp.suggested_reply)
            .await?;
        if !updated {
            return Err(AppError::Conflict(
                "لا يمكن إعادة صياغة طلب تمت معالجته".to_string(),
            ));
        }

        let view = self
            .approvals
            .get_view_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("approval_item".to_string()))?;
        let _ = app.emit("approval:updated", &view);
        Ok(view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_summary_message_contains_required_metadata_and_commands() {
        let msg = format_summary_message(
            "#A104",
            "أحمد محمد",
            "+201012345678",
            "العميل يسأل عن سعر الباقة",
            "أهلاً بك يا أستاذ أحمد!",
        );
        assert!(msg.contains("#A104"));
        assert!(msg.contains("أحمد محمد"));
        assert!(msg.contains("+201012345678"));
        assert!(msg.contains("موافق"));
        assert!(msg.contains("رفض"));
        assert!(msg.contains("تعديل:"));
    }
}
