import {
  ArrowSync20Regular,
  Search20Regular,
  Settings16Regular,
  Sparkle16Filled,
} from '@fluentui/react-icons';
import { ContactAvatar } from '../../components/ContactAvatar';
import { PaginationBar } from '../../components/PaginationBar';
import { ReceiptTicks } from '../../components/ReceiptTicks';
import type { TypingState } from '../../store/uiStore';
import type {
  ContactSummary,
  PaginatedResponse,
  WaConnectionStatus,
  WaSyncStatus,
} from '../../types/api';

export type ChatFilterTab = 'all' | 'with_messages' | 'pending';

interface ChatListSidebarProps {
  data?: PaginatedResponse<ContactSummary>;
  isLoading: boolean;
  search: string;
  filterTab: ChatFilterTab;
  selectedContactId: number | null;
  page: number;
  waState: WaConnectionStatus['state'];
  syncStatus?: WaSyncStatus;
  syncingManual: boolean;
  aiKeyMissing: boolean;
  targetPhoneMissing: boolean;
  typingByContact: Record<number, TypingState>;
  onSearchChange: (val: string) => void;
  onFilterTabChange: (tab: ChatFilterTab) => void;
  onSelectContact: (id: number) => void;
  onPageChange: (page: number) => void;
  onSyncNow: () => void;
  onOpenSettings: () => void;
}

function formatChatTime(unixSec: number): string {
  if (!unixSec) return '';
  const d = new Date(unixSec * 1000);
  const now = new Date();
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const startOfDay = new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const diffDays = Math.round((startOfToday - startOfDay) / 86_400_000);

  if (diffDays === 0) {
    return d.toLocaleTimeString('ar-EG', {
      hour: '2-digit',
      minute: '2-digit',
    });
  }
  if (diffDays === 1) return 'أمس';
  if (diffDays > 1 && diffDays < 7) {
    return d.toLocaleDateString('ar-EG', { weekday: 'long' });
  }
  return d.toLocaleDateString('ar-EG', {
    day: '2-digit',
    month: '2-digit',
    year: '2-digit',
  });
}

export function ChatListSidebar({
  data,
  isLoading,
  search,
  filterTab,
  selectedContactId,
  page,
  waState,
  syncStatus,
  syncingManual,
  aiKeyMissing,
  targetPhoneMissing,
  typingByContact,
  onSearchChange,
  onFilterTabChange,
  onSelectContact,
  onPageChange,
  onSyncNow,
  onOpenSettings,
}: ChatListSidebarProps) {
  const isConnected = waState === 'connected';
  const isSyncing = syncingManual || syncStatus?.state === 'syncing';

  return (
    <section
      aria-label="قائمة الشاتات"
      className="flex h-full w-80 shrink-0 flex-col border-e border-[var(--border-stroke)] bg-[var(--bg-surface)]"
    >
      {/* Header */}
      <div className="px-4 pb-2 pt-4">
        <div className="flex items-center justify-between gap-2">
          <h1 className="m-0 text-lg font-semibold text-[var(--text-primary)]">
            الدردشات
          </h1>

          <button
            type="button"
            disabled={!isConnected || isSyncing}
            onClick={onSyncNow}
            title={
              isConnected
                ? 'مزامنة جهات الاتصال والمحادثات من واتساب'
                : 'اربط واتساب أولاً للمزامنة'
            }
            aria-label="مزامنة المحادثات"
            className="inline-flex cursor-pointer items-center gap-1 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-2.5 py-1 text-xs font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-hover)] disabled:cursor-not-allowed disabled:opacity-40"
          >
            <ArrowSync20Regular className={isSyncing ? 'animate-spin' : ''} />
            <span>{isSyncing ? 'جاري المزامنة...' : 'مزامنة'}</span>
          </button>
        </div>

        {/* Contextual status strip */}
        {!isConnected && (
          <button
            type="button"
            onClick={onOpenSettings}
            className="mt-2.5 flex w-full cursor-pointer items-center justify-between rounded-lg border border-amber-500/30 bg-[var(--accent-warning-bg)] px-2.5 py-1.5 text-start text-[11px] font-medium text-[var(--accent-warning)] hover:opacity-90"
          >
            <span>
              {waState === 'connecting'
                ? 'جاري إعادة الاتصال بواتساب تلقائياً...'
                : 'واتساب غير متصل — اضغط للربط'}
            </span>
            <Settings16Regular className="shrink-0" />
          </button>
        )}

        {isConnected && (aiKeyMissing || targetPhoneMissing) && (
          <button
            type="button"
            onClick={onOpenSettings}
            className="mt-2.5 flex w-full cursor-pointer items-center justify-between rounded-lg border border-[var(--accent-info)]/30 bg-[var(--accent-info-bg)] px-2.5 py-1.5 text-start text-[11px] font-medium text-[var(--accent-info)] hover:opacity-90"
          >
            <span>
              {aiKeyMissing
                ? 'أضف مفتاح API (Gemini/ChatGPT/DeepSeek) لتفعيل التلخيص'
                : 'أضف رقم واتساب الهدف لاستلام الملخصات'}
            </span>
            <Settings16Regular className="shrink-0" />
          </button>
        )}

        {/* Search input */}
        <div className="relative mt-3">
          <Search20Regular className="pointer-events-none absolute start-3 top-1/2 -translate-y-1/2 text-[var(--text-muted)]" />
          <input
            type="search"
            value={search}
            onChange={(e) => onSearchChange(e.target.value)}
            placeholder="بحث بالاسم أو الرقم أو الوصف..."
            className="w-full rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] py-1.5 pe-3 ps-9 text-sm text-[var(--text-primary)] placeholder-[var(--text-muted)] outline-none focus:border-[var(--accent-primary)]"
          />
        </div>

        {/* Simple WhatsApp Filter Pills */}
        <div className="mt-2.5 flex items-center gap-1.5">
          {(
            [
              { id: 'all', label: 'الكل' },
              { id: 'with_messages', label: 'الشاتات' },
              { id: 'pending', label: 'بانتظار موافقة' },
            ] as const
          ).map((tab) => (
            <button
              key={tab.id}
              type="button"
              onClick={() => onFilterTabChange(tab.id)}
              className={`cursor-pointer rounded-full px-2.5 py-1 text-xs font-medium transition-colors ${
                filterTab === tab.id
                  ? 'bg-[var(--accent-primary)] text-white'
                  : 'bg-[var(--bg-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-hover)]'
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>
      </div>

      {/* Chat rows */}
      <div className="flex-1 overflow-y-auto px-2 py-1">
        {isLoading && (
          <div className="p-6 text-center text-xs text-[var(--text-muted)]">
            جاري تحميل المحادثات...
          </div>
        )}

        {!isLoading && (data?.items.length ?? 0) === 0 && (
          <div className="flex flex-col items-center gap-3 px-4 py-10 text-center text-xs leading-relaxed text-[var(--text-muted)]">
            <span>
              {filterTab === 'pending'
                ? 'ممتاز! مفيش ردود منتظرة موافقتك حالياً.'
                : filterTab === 'with_messages'
                  ? 'مفيش محادثات برسائل مسجلة بعد. افتح أي جهة اتصال من تبويب «الكل» أو اضغط جلب الرسائل القديمة.'
                  : isConnected
                    ? 'واتساب متصل! اضغط مزامنة لجلب جهات اتصالك أو أرسل/استقبل رسالة لتظهر هنا فوراً.'
                    : 'لسه مفيش شاتات مسجلة. اربط واتساب من الإعدادات وهتتم المزامنة تلقائياً.'}
            </span>
            {filterTab === 'all' && isConnected && (
              <button
                type="button"
                disabled={isSyncing}
                onClick={onSyncNow}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-primary)] px-3.5 py-1.5 text-xs font-semibold text-white hover:bg-[var(--accent-primary-hover)] disabled:opacity-50"
              >
                <ArrowSync20Regular className={isSyncing ? 'animate-spin' : ''} />
                مزامنة المحادثات الآن
              </button>
            )}
          </div>
        )}

        {data?.items.map((chat, idx) => {
          const active = chat.id === selectedContactId;
          const typing = typingByContact[chat.id];
          const isTyping = typing === 'composing' || typing === 'recording';
          const prevChat = idx > 0 ? data.items[idx - 1] : null;
          const showChatsHeader =
            filterTab === 'all' && idx === 0 && chat.lastMessageAt > 0;
          const showContactsDivider =
            filterTab === 'all' &&
            chat.lastMessageAt === 0 &&
            (idx === 0 || (prevChat !== null && prevChat.lastMessageAt > 0));

          return (
            <div key={chat.id}>
              {showChatsHeader && (
                <div className="px-2.5 pb-1 pt-1 text-[11px] font-semibold text-[var(--accent-primary)]">
                  المحادثات الأخيرة
                </div>
              )}
              {showContactsDivider && (
                <div className="mt-2 border-t border-[var(--border-stroke)] px-2.5 pb-1 pt-2 text-[11px] font-semibold text-[var(--text-muted)]">
                  جهات الاتصال المتزامنة
                </div>
              )}
              <button
                type="button"
                onClick={() => onSelectContact(chat.id)}
                className={`mb-1 flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2.5 text-start transition-colors ${
                  active ? 'bg-[var(--bg-hover)]' : 'hover:bg-[var(--bg-subtle)]'
                }`}
              >
                <ContactAvatar
                  name={chat.displayName}
                  phone={chat.phoneE164}
                  avatarUrl={chat.avatarUrl}
                  isGroup={chat.isGroup}
                  isOnline={chat.isOnline}
                  size="md"
                />

                <div className="min-w-0 flex-1">
                  <div className="flex items-center justify-between gap-2">
                    <span
                      className={`truncate text-sm ${
                        chat.unreadCount > 0
                          ? 'font-semibold text-[var(--text-primary)]'
                          : 'font-medium text-[var(--text-primary)]'
                      }`}
                    >
                      {chat.displayName || chat.phoneE164}
                    </span>
                    <span
                      className={`tabular-nums shrink-0 text-[11px] ${
                        chat.unreadCount > 0
                          ? 'font-semibold text-[var(--accent-primary)]'
                          : 'text-[var(--text-muted)]'
                      }`}
                    >
                      {formatChatTime(chat.lastMessageAt)}
                    </span>
                  </div>

                  <div className="mt-0.5 flex items-center justify-between gap-2">
                    <div className="flex min-w-0 flex-1 items-center gap-1">
                      {!isTyping &&
                        chat.lastMessageDirection === 'OUT' &&
                        chat.lastMessagePreview && (
                          <ReceiptTicks status={chat.lastMessageReceipt} />
                        )}
                      <span
                        className={`truncate text-xs ${
                          isTyping
                            ? 'font-medium text-[var(--accent-primary)]'
                            : chat.unreadCount > 0
                              ? 'font-medium text-[var(--text-primary)]'
                              : 'text-[var(--text-secondary)]'
                        }`}
                      >
                        {typing === 'recording'
                          ? 'يسجّل رسالة صوتية...'
                          : typing === 'composing'
                            ? 'جاري الكتابة...'
                            : chat.lastMessagePreview ||
                              chat.aboutText ||
                              chat.phoneE164}
                      </span>
                    </div>

                    <div className="flex shrink-0 items-center gap-1">
                      {chat.pendingCount > 0 && (
                        <span
                          title="ردود بانتظار موافقتك"
                          className="tabular-nums inline-flex h-5 items-center gap-0.5 rounded-full bg-[var(--accent-info-bg)] px-1.5 text-[10px] font-semibold text-[var(--accent-info)]"
                        >
                          <Sparkle16Filled className="h-3 w-3" />
                          {chat.pendingCount}
                        </span>
                      )}
                      {chat.unreadCount > 0 && (
                        <span
                          title="رسائل غير مقروءة"
                          className="tabular-nums flex h-5 min-w-5 items-center justify-center rounded-full bg-[var(--accent-primary)] px-1.5 text-[11px] font-semibold text-white"
                        >
                          {chat.unreadCount > 99 ? '99+' : chat.unreadCount}
                        </span>
                      )}
                    </div>
                  </div>
                </div>
              </button>
            </div>
          );
        })}
      </div>

      {/* Subtle Pagination */}
      <PaginationBar
        compact
        page={data?.page ?? page}
        pageSize={data?.pageSize ?? 15}
        totalItems={data?.totalItems ?? 0}
        totalPages={data?.totalPages ?? 1}
        onPageChange={onPageChange}
      />
    </section>
  );
}
