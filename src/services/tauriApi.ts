import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AiProviderKind,
  ApiKeyStatus,
  AppSettings,
  ApprovalItemView,
  AuditLogEntry,
  ChatMessage,
  ContactSummary,
  FilterMode,
  PageRequest,
  PaginatedResponse,
  PromptTestResult,
  SavePromptRequest,
  SystemPrompt,
  WaConnectionStatus,
  WaSyncStatus,
} from '../types/api';

export interface TauriApiError {
  code: string;
  message: string;
}

export function extractErrorMessage(err: unknown): string {
  if (typeof err === 'string') return err;
  if (err && typeof err === 'object' && 'message' in err) {
    const m = (err as { message?: unknown }).message;
    if (typeof m === 'string' && m.trim()) return m;
  }
  return 'حدث خطأ غير متوقع، حاول مرة أخرى.';
}

export const tauriApi = {
  // WhatsApp connection & sync
  waConnect: () => invoke<void>('wa_connect'),
  waDisconnect: () => invoke<void>('wa_disconnect'),
  waLogout: () => invoke<void>('wa_logout'),
  waGetStatus: () => invoke<WaConnectionStatus>('wa_get_status'),
  waGetSyncStatus: () => invoke<WaSyncStatus>('wa_get_sync_status'),
  waSyncNow: () => invoke<number>('wa_sync_now'),

  // Approvals (Instinct-style hybrid approval)
  listApprovals: (pageReq: PageRequest, status?: string, search?: string) =>
    invoke<PaginatedResponse<ApprovalItemView>>('list_approvals', {
      pageReq,
      status: status ?? null,
      search: search ?? null,
    }),
  listContactApprovals: (contactId: number) =>
    invoke<ApprovalItemView[]>('list_contact_approvals', { contactId }),
  approveItem: (id: number, editedReply?: string | null) =>
    invoke<ApprovalItemView>('approve_item', {
      id,
      editedReply: editedReply ?? null,
    }),
  rejectItem: (id: number) => invoke<ApprovalItemView>('reject_item', { id }),
  clarifyItem: (id: number) => invoke<string>('clarify_item', { id }),
  regenerateDraft: (id: number, instruction?: string | null) =>
    invoke<ApprovalItemView>('regenerate_draft', {
      id,
      instruction: instruction ?? null,
    }),
  retryFailedItem: (id: number) =>
    invoke<ApprovalItemView>('retry_failed_item', { id }),
  summarizeChatNow: (contactId: number) =>
    invoke<ApprovalItemView>('summarize_chat_now', { contactId }),

  // Chats
  listChats: (
    pageReq: PageRequest,
    search?: string,
    onlyPending = false,
    onlyWithMessages = false
  ) =>
    invoke<PaginatedResponse<ContactSummary>>('list_chats', {
      pageReq,
      search: search ?? null,
      onlyPending,
      onlyWithMessages,
    }),
  getContact: (contactId: number) =>
    invoke<ContactSummary | null>('get_contact', { contactId }),
  fetchContactProfile: (contactId: number) =>
    invoke<ContactSummary>('fetch_contact_profile', { contactId }),
  hydrateContactAvatars: (contactIds: number[]) =>
    invoke<number>('hydrate_contact_avatars', { contactIds }),
  markChatRead: (contactId: number) =>
    invoke<void>('mark_chat_read', { contactId }),
  requestOlderMessages: (contactId: number) =>
    invoke<void>('request_older_messages', { contactId }),
  listChatMessages: (contactId: number, pageReq: PageRequest) =>
    invoke<PaginatedResponse<ChatMessage>>('list_chat_messages', {
      contactId,
      pageReq,
    }),
  sendManualMessage: (
    contactId: number,
    text: string,
    quotedMsgId?: string | null
  ) =>
    invoke<ChatMessage>('send_manual_message', {
      contactId,
      text,
      quotedMsgId: quotedMsgId ?? null,
    }),
  updateContactFilter: (
    contactId: number,
    filterMode: FilterMode,
    customPromptId?: number | null
  ) =>
    invoke<void>('update_contact_filter', {
      contactId,
      filterMode,
      customPromptId: customPromptId ?? null,
    }),

  // System Prompts
  listPrompts: () => invoke<SystemPrompt[]>('list_prompts'),
  savePrompt: (req: SavePromptRequest) =>
    invoke<SystemPrompt>('save_prompt', { req }),
  setDefaultPrompt: (id: number) => invoke<void>('set_default_prompt', { id }),
  deletePrompt: (id: number) => invoke<void>('delete_prompt', { id }),
  testPrompt: (promptBody: string, tone: string, sampleMessage: string) =>
    invoke<PromptTestResult>('test_prompt', {
      promptBody,
      tone,
      sampleMessage,
    }),

  // Settings & Keyring
  getSettings: () => invoke<AppSettings>('get_settings'),
  updateSettings: (settings: AppSettings) =>
    invoke<AppSettings>('update_settings', { settings }),
  saveAiApiKey: (provider: AiProviderKind, apiKey: string) =>
    invoke<ApiKeyStatus>('save_ai_api_key', { provider, apiKey }),
  deleteAiApiKey: (provider: AiProviderKind) =>
    invoke<ApiKeyStatus>('delete_ai_api_key', { provider }),
  getAiApiKeyStatus: () => invoke<ApiKeyStatus[]>('get_ai_api_key_status'),

  // Logs
  listAuditLogs: (pageReq: PageRequest, level?: string | null) =>
    invoke<PaginatedResponse<AuditLogEntry>>('list_audit_logs', {
      pageReq,
      level: level ?? null,
    }),

  // Real-time event subscriptions
  onEvent: <T>(eventName: string, handler: (payload: T) => void): Promise<UnlistenFn> =>
    listen<T>(eventName, (event) => handler(event.payload)),
};
