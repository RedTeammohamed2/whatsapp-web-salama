import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { describe, expect, it, vi, beforeEach, afterEach } from 'vitest';
import App from '../App';

const { sampleContact } = vi.hoisted(() => ({
  sampleContact: {
    id: 1,
    jid: '201012345678@s.whatsapp.net',
    phoneE164: '+201012345678',
    displayName: 'سلامة سويلم',
    avatarUrl: 'https://pps.whatsapp.net/v/sample.jpg',
    aboutText: 'متاح للعمل دائماً',
    isGroup: false,
    filterMode: 'DEFAULT' as const,
    customPromptId: null,
    unreadCount: 1,
    lastSeenAt: 1798665500,
    isOnline: true,
    lastMessageAt: 1798665543,
    lastMessagePreview: 'السلام عليكم',
    lastMessageDirection: 'OUT',
    lastMessageReceipt: 'READ',
    pendingCount: 0,
  },
}));

vi.mock('../services/tauriApi', () => ({
  extractErrorMessage: (e: unknown) => String(e),
  tauriApi: {
    getSettings: vi.fn().mockResolvedValue({
      aiProvider: 'gemini',
      geminiModel: 'gemini-2.5-flash',
      openaiModel: 'gpt-4o-mini',
      deepseekModel: 'deepseek-chat',
      targetSummaryPhone: '+201099999999',
      debounceWindowSecs: 12,
      ignoreGroups: true,
      filterPolicy: 'default_allow',
      confirmBeforeSend: true,
      theme: 'dark',
    }),
    updateSettings: vi.fn().mockResolvedValue({}),
    waGetStatus: vi.fn().mockResolvedValue({
      state: 'connected',
      selfJid: '201067593832@s.whatsapp.net',
      pushName: 'Salama',
      qrData: null,
      lastError: null,
    }),
    waGetSyncStatus: vi.fn().mockResolvedValue({
      state: 'synced',
      syncedChats: 2,
      syncedMessages: 5,
      lastSyncedAt: 1798665500,
    }),
    waSyncNow: vi.fn().mockResolvedValue(2),
    getAiApiKeyStatus: vi.fn().mockResolvedValue([
      { provider: 'gemini', configured: true, maskedKey: '••••••••1234' },
      { provider: 'openai', configured: false, maskedKey: null },
      { provider: 'deepseek', configured: false, maskedKey: null },
    ]),
    listApprovals: vi.fn().mockResolvedValue({
      items: [],
      page: 1,
      pageSize: 1,
      totalItems: 0,
      totalPages: 1,
    }),
    listChats: vi.fn().mockResolvedValue({
      items: [sampleContact],
      page: 1,
      pageSize: 15,
      totalItems: 1,
      totalPages: 1,
    }),
    getContact: vi.fn().mockResolvedValue(sampleContact),
    fetchContactProfile: vi.fn().mockResolvedValue(sampleContact),
    hydrateContactAvatars: vi.fn().mockResolvedValue(0),
    markChatRead: vi.fn().mockResolvedValue(undefined),
    requestOlderMessages: vi.fn().mockResolvedValue(undefined),
    listChatMessages: vi.fn().mockResolvedValue({
      items: [
        {
          id: 10,
          waMessageId: 'M1',
          contactId: 1,
          direction: 'IN',
          body: 'السلام عليكم',
          mediaType: 'text',
          quotedMsgId: null,
          receiptStatus: 'READ',
          batchId: null,
          timestamp: 1798665540,
        },
        {
          id: 11,
          waMessageId: 'M2',
          contactId: 1,
          direction: 'OUT',
          body: 'وعليكم السلام أهلاً بك',
          mediaType: 'text',
          quotedMsgId: 'M1',
          receiptStatus: 'READ',
          batchId: null,
          timestamp: 1798665543,
        },
      ],
      page: 1,
      pageSize: 50,
      totalItems: 2,
      totalPages: 1,
    }),
    listContactApprovals: vi.fn().mockResolvedValue([]),
    listPrompts: vi.fn().mockResolvedValue([
      {
        id: 1,
        title: 'القالب الافتراضي',
        category: 'عام',
        promptBody: 'رد باختصار',
        tone: 'ودود',
        isDefault: true,
        isActive: true,
        createdAt: 1798660000,
        updatedAt: 1798660000,
      },
      {
        id: 2,
        title: 'قالب المبيعات',
        category: 'مبيعات',
        promptBody: 'اشرح الأسعار',
        tone: 'احترافي',
        isDefault: false,
        isActive: true,
        createdAt: 1798660000,
        updatedAt: 1798660000,
      },
    ]),
    listAuditLogs: vi.fn().mockResolvedValue({
      items: [],
      page: 1,
      pageSize: 10,
      totalItems: 0,
      totalPages: 1,
    }),
    onEvent: vi.fn().mockResolvedValue(() => {}),
  },
}));

describe('App full navigation smoke test', () => {
  let errorSpy: ReturnType<typeof vi.spyOn>;
  let warnSpy: ReturnType<typeof vi.spyOn>;

  beforeEach(() => {
    errorSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    warnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});
  });

  afterEach(() => {
    errorSpy.mockRestore();
    warnSpy.mockRestore();
  });

  it('renders rich chat features (avatar, bio panel, read receipts, old history) and all tabs with zero console errors', async () => {
    const qc = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    });

    render(
      <QueryClientProvider client={qc}>
        <App />
      </QueryClientProvider>
    );

    // 1. Chats view loads contact with avatar + read receipt tick
    const contactBtn = await screen.findByText('سلامة سويلم');
    fireEvent.click(contactBtn);
    await waitFor(() => {
      expect(screen.getByText('لخّص وجهّز رد')).toBeInTheDocument();
      expect(screen.getByText('رسائل قديمة')).toBeInTheDocument();
      expect(screen.getAllByLabelText('تمت القراءة').length).toBeGreaterThan(0);
    });

    // Open Contact Profile Panel (shows Bio/About & Avatar)
    fireEvent.click(screen.getByRole('button', { name: 'معلومات جهة الاتصال' }));
    await waitFor(() => {
      expect(screen.getByText('متاح للعمل دائماً')).toBeInTheDocument();
    });

    // 2. Switch to Prompts view
    fireEvent.click(screen.getByRole('button', { name: 'قوالب System Prompt' }));
    await waitFor(() => {
      expect(screen.getByText('قالب المبيعات')).toBeInTheDocument();
    });

    // 3. Switch to Logs view
    fireEvent.click(screen.getByRole('button', { name: 'سجل العمليات' }));
    await waitFor(() => {
      expect(screen.getByText('سجل العمليات')).toBeInTheDocument();
    });

    // 4. Switch to Settings view
    fireEvent.click(screen.getByRole('button', { name: 'ربط واتساب والإعدادات' }));
    await waitFor(() => {
      expect(screen.getByText('حالة ربط واتساب')).toBeInTheDocument();
    });

    expect(errorSpy).not.toHaveBeenCalled();
    expect(warnSpy).not.toHaveBeenCalled();
  });
});
