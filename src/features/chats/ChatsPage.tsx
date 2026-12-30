import { useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { ChatListSidebar } from './ChatListSidebar';
import { ChatThreadView } from './ChatThreadView';
import { extractErrorMessage, tauriApi } from '../../services/tauriApi';
import { useUiStore } from '../../store/uiStore';
import { showToast } from '../../components/FluentAlert';
import type {
  FilterMode,
  WaConnectionStatus,
  WaSyncStatus,
} from '../../types/api';

interface ChatsPageProps {
  confirmBeforeSend: boolean;
  waState: WaConnectionStatus['state'];
  syncStatus?: WaSyncStatus;
  aiKeyMissing: boolean;
  targetPhoneMissing: boolean;
  onOpenSettings: () => void;
}

export function ChatsPage({
  confirmBeforeSend,
  waState,
  syncStatus,
  aiKeyMissing,
  targetPhoneMissing,
  onOpenSettings,
}: ChatsPageProps) {
  const queryClient = useQueryClient();
  const { selectedContactId, setSelectedContactId } = useUiStore();
  const [search, setSearch] = useState('');
  const [onlyPending, setOnlyPending] = useState(false);
  const [page, setPage] = useState(1);
  const [messagePage, setMessagePage] = useState(1);
  const [syncingManual, setSyncingManual] = useState(false);
  const [summarizing, setSummarizing] = useState(false);

  const chatsQuery = useQuery({
    queryKey: ['chats', page, search, onlyPending],
    queryFn: () => tauriApi.listChats({ page, pageSize: 15 }, search, onlyPending),
  });

  const selectedContactQuery = useQuery({
    queryKey: ['selected-contact', selectedContactId],
    enabled: selectedContactId !== null,
    queryFn: () => tauriApi.getContact(selectedContactId!),
  });

  const promptsQuery = useQuery({
    queryKey: ['prompts'],
    queryFn: tauriApi.listPrompts,
  });

  const selectedContact =
    selectedContactQuery.data ??
    chatsQuery.data?.items.find((c) => c.id === selectedContactId) ??
    null;

  const messagesQuery = useQuery({
    queryKey: ['messages', selectedContactId, messagePage],
    enabled: selectedContactId !== null,
    queryFn: () =>
      tauriApi.listChatMessages(selectedContactId!, {
        page: messagePage,
        pageSize: 50,
      }),
  });

  const approvalsQuery = useQuery({
    queryKey: ['contact-approvals', selectedContactId],
    enabled: selectedContactId !== null,
    queryFn: () => tauriApi.listContactApprovals(selectedContactId!),
  });

  const refreshChatState = () => {
    void queryClient.invalidateQueries({ queryKey: ['chats'] });
    void queryClient.invalidateQueries({ queryKey: ['selected-contact', selectedContactId] });
    void queryClient.invalidateQueries({ queryKey: ['messages', selectedContactId] });
    void queryClient.invalidateQueries({
      queryKey: ['contact-approvals', selectedContactId],
    });
    void queryClient.invalidateQueries({ queryKey: ['pending-count'] });
  };

  const handleSyncNow = async () => {
    setSyncingManual(true);
    try {
      const count = await tauriApi.waSyncNow();
      refreshChatState();
      showToast('success', `تمت مزامنة ${count} محادثة وجهات اتصال من واتساب`);
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    } finally {
      setSyncingManual(false);
    }
  };

  const handleSummarizeNow = async () => {
    if (!selectedContactId) return;
    setSummarizing(true);
    try {
      await tauriApi.summarizeChatNow(selectedContactId);
      showToast('success', 'تم تجهيز الملخص والرد المقترح بنجاح');
      refreshChatState();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    } finally {
      setSummarizing(false);
    }
  };

  const handleApprove = async (id: number, editedReply?: string) => {
    try {
      await tauriApi.approveItem(id, editedReply);
      showToast('success', 'تم اعتماد الرد وإرساله للعميل بنجاح');
      refreshChatState();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleReject = async (id: number) => {
    try {
      await tauriApi.rejectItem(id);
      showToast('info', 'تم تجاهل المسودة');
      refreshChatState();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleRetryFailed = async (id: number) => {
    try {
      await tauriApi.retryFailedItem(id);
      showToast('success', 'تمت إعادة الإرسال بنجاح');
      refreshChatState();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleClarify = async (id: number): Promise<string> => {
    try {
      return await tauriApi.clarifyItem(id);
    } catch (err) {
      const msg = extractErrorMessage(err);
      showToast('error', msg);
      throw err;
    }
  };

  const handleRegenerate = async (id: number) => {
    try {
      await tauriApi.regenerateDraft(id, 'صياغة بديلة أوضح وأكثر اختصاراً');
      showToast('success', 'تم توليد صياغة بديلة');
      refreshChatState();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleSendManual = async (text: string) => {
    if (!selectedContactId) return;
    try {
      await tauriApi.sendManualMessage(selectedContactId, text);
      setMessagePage(1);
      refreshChatState();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleUpdateContactConfig = async (
    filterMode: FilterMode,
    customPromptId: number | null
  ) => {
    if (!selectedContactId) return;
    try {
      await tauriApi.updateContactFilter(
        selectedContactId,
        filterMode,
        customPromptId
      );
      showToast('success', 'تم تحديث إعدادات العميل');
      refreshChatState();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  return (
    <div className="flex h-full min-w-0 flex-1 overflow-hidden">
      <ChatListSidebar
        data={chatsQuery.data}
        isLoading={chatsQuery.isLoading}
        search={search}
        onlyPending={onlyPending}
        selectedContactId={selectedContactId}
        page={page}
        waState={waState}
        syncStatus={syncStatus}
        syncingManual={syncingManual}
        aiKeyMissing={aiKeyMissing}
        targetPhoneMissing={targetPhoneMissing}
        onSearchChange={(val) => {
          setSearch(val);
          setPage(1);
        }}
        onFilterChange={(pending) => {
          setOnlyPending(pending);
          setPage(1);
        }}
        onSelectContact={(id) => {
          setSelectedContactId(id);
          setMessagePage(1);
        }}
        onPageChange={setPage}
        onSyncNow={() => void handleSyncNow()}
        onOpenSettings={onOpenSettings}
      />

      <ChatThreadView
        contact={selectedContact}
        messages={messagesQuery.data?.items ?? []}
        messagePage={messagesQuery.data?.page ?? messagePage}
        messageTotalPages={messagesQuery.data?.totalPages ?? 1}
        pendingApprovals={approvalsQuery.data ?? []}
        prompts={promptsQuery.data ?? []}
        confirmBeforeSend={confirmBeforeSend}
        summarizing={summarizing}
        onMessagePageChange={setMessagePage}
        onApprove={handleApprove}
        onReject={handleReject}
        onRetryFailed={handleRetryFailed}
        onClarify={handleClarify}
        onRegenerate={handleRegenerate}
        onSummarizeNow={handleSummarizeNow}
        onSendManual={handleSendManual}
        onUpdateContactConfig={handleUpdateContactConfig}
      />
    </div>
  );
}
