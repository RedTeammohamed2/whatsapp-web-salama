import { Search20Regular } from '@fluentui/react-icons';
import { PaginationBar } from '../../components/PaginationBar';
import type { ContactSummary, PaginatedResponse } from '../../types/api';

interface ChatListSidebarProps {
  data?: PaginatedResponse<ContactSummary>;
  isLoading: boolean;
  search: string;
  onlyPending: boolean;
  selectedContactId: number | null;
  page: number;
  onSearchChange: (val: string) => void;
  onFilterChange: (onlyPending: boolean) => void;
  onSelectContact: (id: number) => void;
  onPageChange: (page: number) => void;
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
  onSearchChange,
  onFilterChange,
  onSelectContact,
  onPageChange,
}: ChatListSidebarProps) {
  return (
    <section
      aria-label="قائمة الشاتات"
      className="flex h-full w-80 shrink-0 flex-col border-e border-[var(--border-stroke)] bg-[var(--bg-surface)]"
    >
      {/* Header */}
      <div className="px-4 pb-2 pt-4">
        <h1 className="m-0 text-lg font-semibold text-[var(--text-primary)]">
          الدردشات
        </h1>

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
          <div className="px-4 py-10 text-center text-xs leading-relaxed text-[var(--text-muted)]">
            {onlyPending
              ? 'ممتاز! مفيش ردود منتظرة موافقتك حالياً.'
              : 'لسه مفيش شاتات مسجلة. اربط واتساب من الإعدادات وهتظهر الرسائل هنا فوراً.'}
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
                {avatarInitial(chat.displayName, chat.phoneE164)}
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
