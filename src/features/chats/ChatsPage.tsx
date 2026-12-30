import { useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { ChatListSidebar } from './ChatListSidebar';
import { ChatThreadView } from './ChatThreadView';
import { extractErrorMessage, tauriApi } from '../../services/tauriApi';
import { useUiStore } from '../../store/uiStore';
import { showToast } from '../../components/FluentAlert';
import type { FilterMode } from '../../types/api';

interface ChatsPageProps {
  confirmBeforeSend: boolean;
}

export function ChatsPage({ confirmBeforeSend }: ChatsPageProps) {
  const queryClient = useQueryClient();
  const { selectedContactId, setSelectedContactId } = useUiStore();
  const [search, setSearch] = useState('');
  const [onlyPending, setOnlyPending] = useState(false);
  const [page, setPage] = useState(1);

  const chatsQuery = useQuery({
    queryKey: ['chats', page, search, onlyPending],
    queryFn: () => tauriApi.listChats({ page, pageSize: 15 }, search, onlyPending),
  });

  const selectedContact =
    chatsQuery.data?.items.find((c) => c.id === selectedContactId) ?? null;

  const messagesQuery = useQuery({
    queryKey: ['messages', selectedContactId],
    enabled: selectedContactId !== null,
    queryFn: () =>
      tauriApi.listChatMessages(selectedContactId!, { page: 1, pageSize: 50 }),
  });

  const approvalsQuery = useQuery({
    queryKey: ['contact-approvals', selectedContactId],
    enabled: selectedContactId !== null,
    queryFn: () => tauriApi.listContactApprovals(selectedContactId!),
  });

  const refreshChatState = () => {
    void queryClient.invalidateQueries({ queryKey: ['chats'] });
    void queryClient.invalidateQueries({ queryKey: ['messages', selectedContactId] });
    void queryClient.invalidateQueries({
      queryKey: ['contact-approvals', selectedContactId],
    });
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
      refreshChatState();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleUpdateFilterMode = async (filterMode: FilterMode) => {
    if (!selectedContactId) return;
    try {
      await tauriApi.updateContactFilter(selectedContactId, filterMode);
      showToast('success', 'تم تحديث حالة مراقبة العميل');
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
        onSearchChange={(val) => {
          setSearch(val);
          setPage(1);
        }}
        onFilterChange={(pending) => {
          setOnlyPending(pending);
          setPage(1);
        }}
        onSelectContact={setSelectedContactId}
        onPageChange={setPage}
      />

      <ChatThreadView
        contact={selectedContact}
        messages={messagesQuery.data?.items ?? []}
        pendingApprovals={approvalsQuery.data ?? []}
        confirmBeforeSend={confirmBeforeSend}
        onApprove={handleApprove}
        onReject={handleReject}
        onClarify={handleClarify}
        onRegenerate={handleRegenerate}
        onSendManual={handleSendManual}
        onUpdateFilterMode={handleUpdateFilterMode}
      />
    </div>
  );
}
