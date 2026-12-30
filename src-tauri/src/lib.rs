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
    SecretsService, SidecarEvent, SidecarManager,
};
use std::path::PathBuf;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Emitter, Manager, WindowEvent};
use tokio::sync::mpsc;
use utils::jid_to_e164;

#[derive(Clone)]
pub struct AppState {
    pub approval_service: ApprovalService,
    pub sidecar: SidecarManager,
    pub secrets: SecretsService,
    pub debounce: DebounceService,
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

fn spawn_background_workers(app_handle: tauri::AppHandle, state: AppState, mut rx: mpsc::Receiver<DebouncedBatch>) {
    // Worker 1: Processes debounced customer message batches through AI + summary forward.
    let approval_svc = state.approval_service.clone();
    let app_for_batch = app_handle.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(batch) = rx.recv().await {
            if let Err(err) = approval_svc.process_debounced_batch(&app_for_batch, batch).await {
                tracing::error!(error = %err, "failed to process debounced batch");
            }
        }
    });

    // Worker 2: Consumes isolated Go sidecar events (QR, status, incoming WhatsApp messages).
    let mut events_rx = state.sidecar.subscribe();
    let state_for_evt = state.clone();
    tauri::async_runtime::spawn(async move {
        while let Ok(evt) = events_rx.recv().await {
            match evt {
                SidecarEvent::QrCode { .. }
                | SidecarEvent::Connected { .. }
                | SidecarEvent::Disconnected { .. } => {
                    let status = state_for_evt.sidecar.get_status().await;
                    let _ = app_handle.emit("wa:status", &status);
                }
                SidecarEvent::Error(msg) => {
                    tracing::warn!(sidecar_error = %msg, "wa-bridge error event");
                    let _ = state_for_evt
                        .approval_service
                        .logs
                        .insert(models::LogLevel::Error, "wa_bridge", &msg, None)
                        .await;
                    let status = state_for_evt.sidecar.get_status().await;
                    let _ = app_handle.emit("wa:status", &status);
                }
                SidecarEvent::IncomingMessage(msg) => {
                    let Ok(settings) = state_for_evt.approval_service.settings.get_all().await else {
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

                    match evaluate_message(
                        &IncomingFilterInput {
                            sender_jid: &msg.sender_jid,
                            is_group: msg.is_group,
                            from_me: msg.from_me,
                            text: &msg.text,
                            contact_filter_mode: filter_mode,
                        },
                        &settings,
                    ) {
                        FilterDecision::Ignore => continue,
                        FilterDecision::OwnerCommand => {
                            let _ = state_for_evt
                                .approval_service
                                .handle_owner_whatsapp_command(
                                    &app_handle,
                                    &msg.text,
                                    msg.quoted_msg_id.as_deref(),
                                )
                                .await;
                        }
                        FilterDecision::ProcessCustomer => {
                            let Some(phone_e164) = jid_to_e164(&msg.sender_jid) else {
                                continue;
                            };
                            let Ok(contact) = state_for_evt
                                .approval_service
                                .contacts
                                .upsert_contact(
                                    &msg.sender_jid,
                                    &phone_e164,
                                    &msg.sender_name,
                                    msg.is_group,
                                    msg.timestamp,
                                )
                                .await
                            else {
                                continue;
                            };

                            let Ok(Some(db_msg_id)) = state_for_evt
                                .approval_service
                                .messages
                                .insert_message(
                                    &msg.wa_msg_id,
                                    contact.id,
                                    "IN",
                                    &msg.text,
                                    None,
                                    msg.timestamp,
                                )
                                .await
                            else {
                                continue;
                            };

                            let _ = app_handle.emit("message:received", &contact.id);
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
        }
    });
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
            let log_guard = std::sync::Arc::new(config::logging::init_tracing(&data_dir.join("logs")));

            let app_db_path = data_dir.join("salama_wa.db");
            let session_db_path = data_dir.join("wa_session.db");
            let db_url = format!(
                "sqlite://{}",
                app_db_path.to_string_lossy().replace('\\', "/")
            );

            let pool = tauri::async_runtime::block_on(init_db_pool(&db_url))
                .expect("failed to initialize SQLite database");

            let secrets = SecretsService::new();
            let ai = AiOrchestratorService::new(secrets.clone());
            let sidecar_bin = resolve_sidecar_binary(app);
            let sidecar = SidecarManager::new(sidecar_bin, session_db_path);
            let rate_limiter = OutboundRateLimiter::default();

            let approval_service = ApprovalService {
                contacts: ContactRepo::new(pool.clone()),
                messages: MessageRepo::new(pool.clone()),
                approvals: ApprovalRepo::new(pool.clone()),
                prompts: PromptRepo::new(pool.clone()),
                settings: SettingsRepo::new(pool.clone()),
                logs: AuditLogRepo::new(pool),
                ai,
                sidecar: sidecar.clone(),
                rate_limiter,
            };

            let (tx, rx) = mpsc::channel(128);
            let debounce = DebounceService::new(tx);

            let state = AppState {
                approval_service,
                sidecar,
                secrets,
                debounce,
                _log_guard: log_guard,
            };

            spawn_background_workers(app.handle().clone(), state.clone(), rx);
            app.manage(state);

            let _ = setup_tray(app);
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
            commands::approval_cmd::list_approvals,
            commands::approval_cmd::list_contact_approvals,
            commands::approval_cmd::approve_item,
            commands::approval_cmd::reject_item,
            commands::approval_cmd::clarify_item,
            commands::approval_cmd::regenerate_draft,
            commands::approval_cmd::retry_failed_item,
            commands::chat_cmd::list_chats,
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
