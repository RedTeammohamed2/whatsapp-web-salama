import { useEffect, useRef, useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { ChatListSidebar, type ChatFilterTab } from './ChatListSidebar';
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
  const { selectedContactId, setSelectedContactId, typingByContact } =
    useUiStore();
  const [search, setSearch] = useState('');
  const [filterTab, setFilterTab] = useState<ChatFilterTab>('all');
  const [page, setPage] = useState(1);
  const [messagePage, setMessagePage] = useState(1);
  const [syncingManual, setSyncingManual] = useState(false);
  const [summarizing, setSummarizing] = useState(false);
  const [loadingHistory, setLoadingHistory] = useState(false);
  const [refreshingProfile, setRefreshingProfile] = useState(false);
  const avatarRequestedRef = useRef<Set<number>>(new Set());

  const onlyPending = filterTab === 'pending';
  // When searching, always search across all synced contacts so any contact is found immediately.
  const onlyWithMessages = filterTab === 'with_messages' && !search.trim();

  const chatsQuery = useQuery({
    queryKey: ['chats', page, search, onlyPending, onlyWithMessages],
    queryFn: () =>
      tauriApi.listChats(
        { page, pageSize: 15 },
        search,
        onlyPending,
        onlyWithMessages
      ),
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

  // Automatically load real WhatsApp profile pictures for every visible contact on the current sidebar page.
  useEffect(() => {
    if (waState !== 'connected') return;
    const items = chatsQuery.data?.items;
    if (!items || items.length === 0) return;

    const missingIds = items
      .filter((c) => !c.avatarUrl && !avatarRequestedRef.current.has(c.id))
      .map((c) => c.id);

    if (missingIds.length === 0) return;
    for (const id of missingIds) {
      avatarRequestedRef.current.add(id);
    }

    let cancelled = false;
    void tauriApi
      .hydrateContactAvatars(missingIds)
      .then((updated) => {
        if (!cancelled && updated > 0) {
          void queryClient.invalidateQueries({ queryKey: ['chats'] });
          void queryClient.invalidateQueries({ queryKey: ['selected-contact'] });
        }
      })
      .catch(() => {
        // Non-fatal if WhatsApp temporarily declines avatar preview requests
      });

    return () => {
      cancelled = true;
    };
  }, [chatsQuery.data?.items, waState, queryClient]);

  // Auto-fetch WhatsApp avatar, About/Bio, subscribe presence, and send read receipt when opening a chat.
  useEffect(() => {
    if (!selectedContactId || waState !== 'connected') return;
    let cancelled = false;

    const hydrateSelected = async () => {
      try {
        await tauriApi.markChatRead(selectedContactId);
      } catch {
        // Non-fatal if offline or no unread messages
      }
      if (cancelled) return;
      try {
        await tauriApi.fetchContactProfile(selectedContactId);
        if (!cancelled) {
          void queryClient.invalidateQueries({
            queryKey: ['selected-contact', selectedContactId],
          });
          void queryClient.invalidateQueries({ queryKey: ['chats'] });
        }
      } catch {
        // Non-fatal when privacy hides profile info
      }
    };

    void hydrateSelected();
    return () => {
      cancelled = true;
    };
  }, [selectedContactId, waState, queryClient]);

  const refreshChatState = () => {
    void queryClient.invalidateQueries({ queryKey: ['chats'] });
    void queryClient.invalidateQueries({
      queryKey: ['selected-contact', selectedContactId],
    });
    void queryClient.invalidateQueries({
      queryKey: ['messages', selectedContactId],
    });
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

  const handleRefreshProfile = async () => {
    if (!selectedContactId) return;
    setRefreshingProfile(true);
    try {
      await tauriApi.fetchContactProfile(selectedContactId);
      refreshChatState();
      showToast('success', 'تم تحديث الصورة والوصف من واتساب');
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    } finally {
      setRefreshingProfile(false);
    }
  };

  const handleRequestOlderHistory = async () => {
    if (!selectedContactId) return;
    setLoadingHistory(true);
    try {
      await tauriApi.requestOlderMessages(selectedContactId);
      showToast(
        'info',
        'تم إرسال طلب جلب الرسائل القديمة لهاتفك — ستظهر تلقائياً خلال لحظات'
      );
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    } finally {
      setLoadingHistory(false);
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

  const handleSendManual = async (
    text: string,
    quotedMsgId?: string | null
  ) => {
    if (!selectedContactId) return;
    try {
      await tauriApi.sendManualMessage(selectedContactId, text, quotedMsgId);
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
        filterTab={filterTab}
        selectedContactId={selectedContactId}
        page={page}
        waState={waState}
        syncStatus={syncStatus}
        syncingManual={syncingManual}
        aiKeyMissing={aiKeyMissing}
        targetPhoneMissing={targetPhoneMissing}
        typingByContact={typingByContact}
        onSearchChange={(val) => {
          setSearch(val);
          setPage(1);
        }}
        onFilterTabChange={(tab) => {
          setFilterTab(tab);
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
        typingState={
          selectedContact ? typingByContact[selectedContact.id] : undefined
        }
        confirmBeforeSend={confirmBeforeSend}
        summarizing={summarizing}
        loadingHistory={loadingHistory}
        refreshingProfile={refreshingProfile}
        onMessagePageChange={setMessagePage}
        onRequestOlderHistory={handleRequestOlderHistory}
        onRefreshProfile={handleRefreshProfile}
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
