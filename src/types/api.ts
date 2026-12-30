export type ThemeMode = 'dark' | 'light';
export type ActiveNav = 'chats' | 'prompts' | 'settings' | 'logs';

export type FilterMode = 'DEFAULT' | 'WHITELIST' | 'BLACKLIST';
export type FilterPolicy = 'default_allow' | 'whitelist_only';
export type AiProviderKind = 'gemini' | 'openai' | 'deepseek';
export type ApprovalStatus =
  | 'PENDING'
  | 'SENDING'
  | 'SENT'
  | 'REJECTED'
  | 'EXPIRED'
  | 'FAILED';
export type ApprovedVia = 'DESKTOP_UI' | 'WHATSAPP_CMD';
export type MessageDirection = 'IN' | 'OUT';
export type ReceiptStatus = 'PENDING' | 'SENT' | 'DELIVERED' | 'READ' | 'PLAYED';
export type LogLevel = 'INFO' | 'WARN' | 'ERROR';

export interface PageRequest {
  page: number;
  pageSize: number;
}

export interface PaginatedResponse<T> {
  items: T[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
}

export interface ContactSummary {
  id: number;
  jid: string;
  phoneE164: string;
  displayName: string;
  avatarUrl: string;
  aboutText: string;
  isGroup: boolean;
  filterMode: FilterMode;
  customPromptId: number | null;
  unreadCount: number;
  lastSeenAt: number;
  isOnline: boolean;
  lastMessageAt: number;
  lastMessagePreview: string;
  lastMessageDirection: string;
  lastMessageReceipt: string;
  pendingCount: number;
}

export interface ChatMessage {
  id: number;
  waMessageId: string;
  contactId: number;
  direction: MessageDirection;
  body: string;
  mediaType: string;
  quotedMsgId: string | null;
  receiptStatus: ReceiptStatus;
  batchId: string | null;
  timestamp: number;
}

export interface ApprovalItemView {
  id: number;
  shortCode: string;
  contactId: number;
  contactName: string;
  contactPhone: string;
  promptId: number | null;
  aiProvider: AiProviderKind;
  aiModel: string;
  sourcePreview: string;
  summaryText: string;
  suggestedReply: string;
  finalReply: string | null;
  summaryWaMsgId: string | null;
  status: ApprovalStatus;
  approvedVia: ApprovedVia | null;
  errorMessage: string | null;
  createdAt: number;
  resolvedAt: number | null;
}

export interface SystemPrompt {
  id: number;
  title: string;
  category: string;
  promptBody: string;
  tone: string;
  isDefault: boolean;
  isActive: boolean;
  createdAt: number;
  updatedAt: number;
}

export interface SavePromptRequest {
  id?: number | null;
  title: string;
  category: string;
  promptBody: string;
  tone: string;
  isDefault?: boolean;
  isActive?: boolean;
}

export interface AppSettings {
  aiProvider: AiProviderKind;
  geminiModel: string;
  openaiModel: string;
  deepseekModel: string;
  targetSummaryPhone: string;
  debounceWindowSecs: number;
  ignoreGroups: boolean;
  filterPolicy: FilterPolicy;
  confirmBeforeSend: boolean;
  theme: ThemeMode;
}

export interface ApiKeyStatus {
  provider: AiProviderKind;
  configured: boolean;
  maskedKey: string | null;
}

export interface WaConnectionStatus {
  state: 'disconnected' | 'connecting' | 'qr_ready' | 'connected' | 'error';
  selfJid: string | null;
  pushName: string | null;
  qrData: string | null;
  lastError: string | null;
}

export interface AuditLogEntry {
  id: number;
  level: LogLevel;
  module: string;
  message: string;
  metadataJson: string | null;
  createdAt: number;
}

export interface PromptTestResult {
  summaryText: string;
  suggestedReply: string;
  intent: string;
}

export interface WaSyncStatus {
  state: 'idle' | 'syncing' | 'synced';
  syncedChats: number;
  syncedMessages: number;
  lastSyncedAt: number | null;
}

export interface SystemNotice {
  level: 'info' | 'warning' | 'error';
  message: string;
}

export interface ChatTypingEvent {
  contactId: number;
  jid: string;
  state: 'composing' | 'recording' | 'paused';
}

export interface ContactPresenceEvent {
  contactId: number;
  isOnline: boolean;
  lastSeenAt: number;
}
