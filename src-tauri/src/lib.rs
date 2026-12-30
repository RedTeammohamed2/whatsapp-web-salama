pub mod commands;
pub mod config;
pub mod models;
pub mod repositories;
pub mod services;
pub mod utils;

use repositories::{
    init_db_pool, ApprovalRepo, AuditLogRepo, ContactRepo, MessageRepo, PromptRepo, SettingsRepo,
};
use services::filter_service::{evaluate_message, FilterDecision, IncomingFilterInput};
use services::{
    AiOrchestratorService, ApprovalService, DebounceService, DebouncedBatch, OutboundRateLimiter,
    SecretsService, SidecarEvent, SidecarManager, SyncService,
};
use std::collections::HashSet;
use std::path::PathBuf;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Emitter, Manager, WindowEvent};
use tokio::sync::{mpsc, Mutex};
use utils::jid_to_contact_identifier;

#[derive(Clone)]
pub struct AppState {
    pub approval_service: ApprovalService,
    pub sync_service: SyncService,
    pub sidecar: SidecarManager,
    pub secrets: SecretsService,
    pub debounce: DebounceService,
    pub avatar_checked: std::sync::Arc<Mutex<HashSet<i64>>>,
    pub _log_guard: std::sync::Arc<Option<tracing_appender::non_blocking::WorkerGuard>>,
}

fn resolve_sidecar_binary(app: &tauri::App) -> PathBuf {
    let exe_names: &[&str] = if cfg!(windows) {
        &["wa-bridge.exe", "wa-bridge-x86_64-pc-windows-msvc.exe"]
    } else {
        &["wa-bridge"]
    };

    if let Ok(current_exe) = std::env::current_exe() {
        if let Some(dir) = current_exe.parent() {
            for name in exe_names {
                let sibling = dir.join(name);
                if sibling.exists() {
                    return sibling;
                }
            }
        }
    }

    if let Ok(res_dir) = app.path().resource_dir() {
        for name in exe_names {
            let bundled = res_dir.join("binaries").join(name);
            if bundled.exists() {
                return bundled;
            }
            let direct = res_dir.join(name);
            if direct.exists() {
                return direct;
            }
        }
    }

    PathBuf::from("binaries").join(exe_names[0])
}

fn spawn_background_workers(
    app_handle: tauri::AppHandle,
    state: AppState,
    mut rx: mpsc::Receiver<DebouncedBatch>,
) {
    // Worker 1: Processes debounced customer message batches through AI + summary forward.
    let approval_svc = state.approval_service.clone();
    let app_for_batch = app_handle.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(batch) = rx.recv().await {
            if let Err(err) = approval_svc
                .process_debounced_batch(&app_for_batch, batch)
                .await
            {
                tracing::error!(error = %err, "failed to process debounced batch");
            }
        }
    });

    // Worker 2: Consumes isolated Go sidecar events (QR, status, history/contacts sync, live messages).
    let mut events_rx = state.sidecar.subscribe();
    let state_for_evt = state.clone();
    let app_for_evt = app_handle.clone();
    tauri::async_runtime::spawn(async move {
        while let Ok(evt) = events_rx.recv().await {
            match evt {
                SidecarEvent::QrCode { .. }
                | SidecarEvent::Connected { .. }
                | SidecarEvent::Disconnected { .. } => {
                    let status = state_for_evt.sidecar.get_status().await;
                    tracing::info!(wa_state = %status.state, "whatsapp connection state changed");
                    let _ = app_for_evt.emit("wa:status", &status);
                }
                SidecarEvent::SyncStatus(sync_st) => {
                    let _ = app_for_evt.emit("wa:sync", &sync_st);
                }
                SidecarEvent::ContactsSync(payload) => {
                    let is_final = payload.is_final;
                    let total = payload.total_contacts;
                    match state_for_evt.sync_service.ingest_contacts(payload).await {
                        Ok(count) => {
                            if is_final {
                                tracing::info!(synced_contacts = total.max(count), "ingested whatsapp contacts sync");
                                let _ = app_for_evt.emit("chats:synced", total.max(count));
                                let _ = app_for_evt.emit("logs:updated", ());
                            }
                        }
                        Err(err) => {
                            tracing::error!(error = %err, "failed to ingest contacts sync");
                        }
                    }
                }
                SidecarEvent::HistorySync(payload) => {
                    let is_final = payload.is_final;
                    match state_for_evt.sync_service.ingest_history(payload).await {
                        Ok((contacts_count, msgs_count)) => {
                            if is_final {
                                tracing::info!(
                                    synced_contacts = contacts_count,
                                    synced_messages = msgs_count,
                                    "ingested whatsapp history sync"
                                );
                                let _ = app_for_evt.emit("chats:synced", msgs_count);
                                let _ = app_for_evt.emit("logs:updated", ());
                            }
                        }
                        Err(err) => {
                            tracing::error!(error = %err, "failed to ingest history sync");
                        }
                    }
                }
                SidecarEvent::Error(msg) => {
                    tracing::warn!(sidecar_error = %msg, "wa-bridge error event");
                    let _ = state_for_evt
                        .approval_service
                        .logs
                        .insert(models::LogLevel::Error, "wa_bridge", &msg, None)
                        .await;
                    let status = state_for_evt.sidecar.get_status().await;
                    let _ = app_for_evt.emit("wa:status", &status);
                    let _ = app_for_evt.emit("logs:updated", ());
                }
                SidecarEvent::Receipt(receipt) => {
                    if let Ok(updated) = state_for_evt
                        .approval_service
                        .messages
                        .update_receipt_status(&receipt.message_ids, &receipt.status)
                        .await
                    {
                        if updated > 0 {
                            let _ = app_for_evt.emit("receipt:updated", &receipt.chat_jid);
                        }
                    }
                }
                SidecarEvent::Presence(pres) => {
                    if let Ok(Some(contact_id)) = state_for_evt
                        .approval_service
                        .contacts
                        .update_presence_by_jid(&pres.chat_jid, pres.is_online, pres.last_seen)
                        .await
                    {
                        let _ = app_for_evt.emit(
                            "contact:presence",
                            models::ContactPresenceEvent {
                                contact_id,
                                is_online: pres.is_online,
                                last_seen_at: pres.last_seen,
                            },
                        );
                    }
                }
                SidecarEvent::ChatPresence(cp) => {
                    if let Ok(Some(contact)) = state_for_evt
                        .approval_service
                        .contacts
                        .find_by_jid(&cp.chat_jid)
                        .await
                    {
                        let _ = app_for_evt.emit(
                            "contact:typing",
                            models::ChatTypingEvent {
                                contact_id: contact.id,
                                jid: cp.chat_jid,
                                state: cp.state,
                            },
                        );
                    }
                }
                SidecarEvent::IncomingMessage(msg) => {
                    let Ok(settings) = state_for_evt.approval_service.settings.get_all().await
                    else {
                        continue;
                    };

                    let existing_contact = state_for_evt
                        .approval_service
                        .contacts
                        .find_by_jid(&msg.sender_jid)
                        .await
                        .ok()
                        .flatten();
                    let filter_mode = existing_contact
                        .as_ref()
                        .map(|c| c.filter_mode.as_str())
                        .unwrap_or("DEFAULT");

                    let decision = evaluate_message(
                        &IncomingFilterInput {
                            sender_jid: &msg.sender_jid,
                            is_group: msg.is_group,
                            from_me: msg.from_me,
                            text: &msg.text,
                            contact_filter_mode: filter_mode,
                        },
                        &settings,
                    );

                    // 1. Handle Owner Quick-Reply command (or ignore self-summary echo) first.
                    if decision == FilterDecision::OwnerCommand {
                        if let Ok(consumed) = state_for_evt
                            .approval_service
                            .handle_owner_whatsapp_command(
                                &app_for_evt,
                                &msg.wa_msg_id,
                                &msg.text,
                                msg.quoted_msg_id.as_deref(),
                            )
                            .await
                        {
                            if consumed {
                                continue;
                            }
                        }
                    }

                    // 2. Always persist valid chat messages (both IN & OUT from phone/desktop)
                    //    so the WhatsApp-native chat list & timeline stay 100% synchronized.
                    let Some(phone_id) = jid_to_contact_identifier(&msg.sender_jid) else {
                        continue;
                    };

                    let Ok(contact) = state_for_evt
                        .approval_service
                        .contacts
                        .upsert_contact(
                            &msg.sender_jid,
                            &phone_id,
                            &msg.sender_name,
                            msg.is_group,
                            msg.timestamp,
                        )
                        .await
                    else {
                        continue;
                    };

                    let direction = if msg.from_me { "OUT" } else { "IN" };
                    let Ok(Some(db_msg_id)) = state_for_evt
                        .approval_service
                        .messages
                        .insert_rich_message(
                            &msg.wa_msg_id,
                            contact.id,
                            direction,
                            &msg.text,
                            &msg.media_type,
                            msg.quoted_msg_id.as_deref(),
                            "SENT",
                            None,
                            msg.timestamp,
                        )
                        .await
                    else {
                        continue;
                    };

                    if !msg.from_me {
                        let _ = state_for_evt
                            .approval_service
                            .contacts
                            .increment_unread(contact.id)
                            .await;
                    }

                    let _ = app_for_evt.emit("message:received", &contact.id);

                    // 3. Only trigger AI Debounce + Summary + Approval when FilterDecision allows it.
                    if decision == FilterDecision::ProcessCustomer {
                        state_for_evt
                            .debounce
                            .enqueue(
                                contact.id,
                                contact.jid,
                                contact.display_name,
                                db_msg_id,
                                msg.text,
                                settings.debounce_window_secs,
                            )
                            .await;
                    }
                }
            }
        }
    });

    // Worker 3: Auto-reconnect & auto-sync on startup when a saved WhatsApp session already exists.
    if state.sidecar.has_saved_session() {
        let sidecar = state.sidecar.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(600)).await;
            tracing::info!("saved whatsapp session detected; auto-connecting...");
            if let Err(err) = sidecar.connect().await {
                tracing::warn!(error = %err, "auto-connect on startup failed");
            }
        });
    }
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "فتح سلامة واتساب", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "إنهاء التطبيق", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

    if let Some(icon) = app.default_window_icon().cloned() {
        TrayIconBuilder::new()
            .icon(icon)
            .menu(&menu)
            .tooltip("سلامة واتساب")
            .on_menu_event(|app, event| match event.id.as_ref() {
                "show" => {
                    if let Some(win) = app.get_webview_window("main") {
                        let _ = win.show();
                        let _ = win.set_focus();
                    }
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            })
            .build(app)?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("."));
            let _ = std::fs::create_dir_all(&data_dir);
            let log_guard =
                std::sync::Arc::new(config::logging::init_tracing(&data_dir.join("logs")));

            let app_db_path = data_dir.join("salama_wa.db");
            let session_db_path = data_dir.join("wa_session.db");
            let db_url = format!(
                "sqlite://{}",
                app_db_path.to_string_lossy().replace('\\', "/")
            );

            let pool = tauri::async_runtime::block_on(init_db_pool(&db_url))
                .expect("failed to initialize SQLite database");

            let contacts_repo = ContactRepo::new(pool.clone());
            let messages_repo = MessageRepo::new(pool.clone());
            let logs_repo = AuditLogRepo::new(pool.clone());

            let secrets = SecretsService::new();
            let ai = AiOrchestratorService::new(secrets.clone());
            let sidecar_bin = resolve_sidecar_binary(app);
            let sidecar = SidecarManager::new(sidecar_bin, session_db_path);
            let rate_limiter = OutboundRateLimiter::default();

            let sync_service = SyncService::new(
                contacts_repo.clone(),
                messages_repo.clone(),
                logs_repo.clone(),
            );

            let approval_service = ApprovalService {
                contacts: contacts_repo,
                messages: messages_repo,
                approvals: ApprovalRepo::new(pool.clone()),
                prompts: PromptRepo::new(pool.clone()),
                settings: SettingsRepo::new(pool),
                logs: logs_repo,
                ai,
                sidecar: sidecar.clone(),
                rate_limiter,
            };

            let (tx, rx) = mpsc::channel(128);
            let debounce = DebounceService::new(tx);

            let state = AppState {
                approval_service,
                sync_service,
                sidecar,
                secrets,
                debounce,
                avatar_checked: std::sync::Arc::new(Mutex::new(HashSet::new())),
                _log_guard: log_guard,
            };

            spawn_background_workers(app.handle().clone(), state.clone(), rx);
            app.manage(state);

            let _ = setup_tray(app);
            tracing::info!("Salama WA backend initialized");
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::connection_cmd::wa_connect,
            commands::connection_cmd::wa_disconnect,
            commands::connection_cmd::wa_logout,
            commands::connection_cmd::wa_get_status,
            commands::connection_cmd::wa_get_sync_status,
            commands::connection_cmd::wa_sync_now,
            commands::approval_cmd::list_approvals,
            commands::approval_cmd::list_contact_approvals,
            commands::approval_cmd::approve_item,
            commands::approval_cmd::reject_item,
            commands::approval_cmd::clarify_item,
            commands::approval_cmd::regenerate_draft,
            commands::approval_cmd::retry_failed_item,
            commands::approval_cmd::summarize_chat_now,
            commands::chat_cmd::list_chats,
            commands::chat_cmd::get_contact,
            commands::chat_cmd::fetch_contact_profile,
            commands::chat_cmd::hydrate_contact_avatars,
            commands::chat_cmd::mark_chat_read,
            commands::chat_cmd::request_older_messages,
            commands::chat_cmd::list_chat_messages,
            commands::chat_cmd::send_manual_message,
            commands::chat_cmd::update_contact_filter,
            commands::prompt_cmd::list_prompts,
            commands::prompt_cmd::save_prompt,
            commands::prompt_cmd::set_default_prompt,
            commands::prompt_cmd::delete_prompt,
            commands::prompt_cmd::test_prompt,
            commands::settings_cmd::get_settings,
            commands::settings_cmd::update_settings,
            commands::settings_cmd::save_ai_api_key,
            commands::settings_cmd::delete_ai_api_key,
            commands::settings_cmd::get_ai_api_key_status,
            commands::logs_cmd::list_audit_logs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Salama WA");
}
