import {
  ArrowSync20Regular,
  People16Regular,
  Search20Regular,
  Settings16Regular,
} from '@fluentui/react-icons';
import { PaginationBar } from '../../components/PaginationBar';
import type {
  ContactSummary,
  PaginatedResponse,
  WaConnectionStatus,
  WaSyncStatus,
} from '../../types/api';

interface ChatListSidebarProps {
  data?: PaginatedResponse<ContactSummary>;
  isLoading: boolean;
  search: string;
  onlyPending: boolean;
  selectedContactId: number | null;
  page: number;
  waState: WaConnectionStatus['state'];
  syncStatus?: WaSyncStatus;
  syncingManual: boolean;
  aiKeyMissing: boolean;
  targetPhoneMissing: boolean;
  onSearchChange: (val: string) => void;
  onFilterChange: (onlyPending: boolean) => void;
  onSelectContact: (id: number) => void;
  onPageChange: (page: number) => void;
  onSyncNow: () => void;
  onOpenSettings: () => void;
}

function formatTime(unixSec: number): string {
  if (!unixSec) return '';
  return new Date(unixSec * 1000).toLocaleTimeString('ar-EG', {
    hour: '2-digit',
    minute: '2-digit',
  });
}

function avatarInitial(name: string, phone: string): string {
  const clean = name.trim();
  if (clean.length > 0) return clean.charAt(0);
  return phone.slice(-2);
}

export function ChatListSidebar({
  data,
  isLoading,
  search,
  onlyPending,
  selectedContactId,
  page,
  waState,
  syncStatus,
  syncingManual,
  aiKeyMissing,
  targetPhoneMissing,
  onSearchChange,
  onFilterChange,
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
            placeholder="بحث بالاسم أو الرقم..."
            className="w-full rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] py-1.5 pe-3 ps-9 text-sm text-[var(--text-primary)] placeholder-[var(--text-muted)] outline-none focus:border-[var(--accent-primary)]"
          />
        </div>

        {/* Simple WhatsApp Filter Pills */}
        <div className="mt-2.5 flex items-center gap-2">
          <button
            type="button"
            onClick={() => onFilterChange(false)}
            className={`cursor-pointer rounded-full px-3 py-1 text-xs font-medium transition-colors ${
              !onlyPending
                ? 'bg-[var(--accent-primary)] text-white'
                : 'bg-[var(--bg-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-hover)]'
            }`}
          >
            الكل
          </button>
          <button
            type="button"
            onClick={() => onFilterChange(true)}
            className={`cursor-pointer rounded-full px-3 py-1 text-xs font-medium transition-colors ${
              onlyPending
                ? 'bg-[var(--accent-primary)] text-white'
                : 'bg-[var(--bg-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-hover)]'
            }`}
          >
            بانتظار موافقة
          </button>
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
              {onlyPending
                ? 'ممتاز! مفيش ردود منتظرة موافقتك حالياً.'
                : isConnected
                  ? 'واتساب متصل! اضغط مزامنة لجلب جهات اتصالك أو أرسل/استقبل رسالة لتظهر هنا فوراً.'
                  : 'لسه مفيش شاتات مسجلة. اربط واتساب من الإعدادات وهتتم المزامنة تلقائياً.'}
            </span>
            {!onlyPending && isConnected && (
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

        {data?.items.map((chat) => {
          const active = chat.id === selectedContactId;
          return (
            <button
              key={chat.id}
              type="button"
              onClick={() => onSelectContact(chat.id)}
              className={`mb-1 flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2.5 text-start transition-colors ${
                active ? 'bg-[var(--bg-hover)]' : 'hover:bg-[var(--bg-subtle)]'
              }`}
            >
              <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-[var(--accent-info-bg)] text-sm font-semibold text-[var(--accent-info)]">
                {chat.isGroup ? (
                  <People16Regular />
                ) : (
                  avatarInitial(chat.displayName, chat.phoneE164)
                )}
              </div>

              <div className="min-w-0 flex-1">
                <div className="flex items-center justify-between gap-2">
                  <span className="truncate text-sm font-medium text-[var(--text-primary)]">
                    {chat.displayName || chat.phoneE164}
                  </span>
                  <span className="tabular-nums shrink-0 text-[11px] text-[var(--text-muted)]">
                    {formatTime(chat.lastMessageAt)}
                  </span>
                </div>
                <div className="mt-0.5 flex items-center justify-between gap-2">
                  <span className="truncate text-xs text-[var(--text-secondary)]">
                    {chat.lastMessagePreview || chat.phoneE164}
                  </span>
                  {chat.pendingCount > 0 && (
                    <span className="tabular-nums flex h-5 min-w-5 shrink-0 items-center justify-center rounded-full bg-[var(--accent-primary)] px-1.5 text-[11px] font-semibold text-white">
                      {chat.pendingCount}
                    </span>
                  )}
                </div>
              </div>
            </button>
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
