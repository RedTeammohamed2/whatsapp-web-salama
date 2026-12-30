import {
  ArrowSync16Regular,
  Copy16Regular,
  Dismiss20Regular,
} from '@fluentui/react-icons';
import { ContactAvatar } from '../../components/ContactAvatar';
import { showToast } from '../../components/FluentAlert';
import type { ContactSummary, FilterMode, SystemPrompt } from '../../types/api';

interface ContactProfilePanelProps {
  contact: ContactSummary;
  prompts: SystemPrompt[];
  refreshing: boolean;
  onClose: () => void;
  onRefreshProfile: () => void;
  onUpdateConfig: (filterMode: FilterMode, customPromptId: number | null) => void;
}

function formatLastSeen(unixSec: number): string {
  if (!unixSec) return 'غير متاح';
  return new Date(unixSec * 1000).toLocaleString('ar-EG', {
    dateStyle: 'medium',
    timeStyle: 'short',
  });
}

export function ContactProfilePanel({
  contact,
  prompts,
  refreshing,
  onClose,
  onRefreshProfile,
  onUpdateConfig,
}: ContactProfilePanelProps) {
  const handleCopyPhone = async () => {
    try {
      await navigator.clipboard.writeText(contact.phoneE164);
      showToast('success', 'تم نسخ الرقم');
    } catch {
      showToast('info', contact.phoneE164);
    }
  };

  return (
    <aside
      aria-label="معلومات جهة الاتصال"
      className="flex h-full w-72 shrink-0 flex-col border-s border-[var(--border-stroke)] bg-[var(--bg-surface)]"
    >
      {/* Header */}
      <div className="flex items-center justify-between border-b border-[var(--border-stroke)] px-4 py-3">
        <span className="text-sm font-semibold text-[var(--text-primary)]">
          {contact.isGroup ? 'معلومات المجموعة' : 'معلومات جهة الاتصال'}
        </span>
        <button
          type="button"
          aria-label="إغلاق معلومات جهة الاتصال"
          onClick={onClose}
          className="cursor-pointer rounded-lg p-1 text-[var(--text-secondary)] hover:bg-[var(--bg-hover)]"
        >
          <Dismiss20Regular />
        </button>
      </div>

      {/* Body */}
      <div className="flex flex-1 flex-col gap-4 overflow-y-auto p-4">
        {/* Large Avatar + Name */}
        <div className="flex flex-col items-center text-center">
          <ContactAvatar
            name={contact.displayName}
            phone={contact.phoneE164}
            avatarUrl={contact.avatarUrl}
            isGroup={contact.isGroup}
            isOnline={contact.isOnline}
            size="lg"
          />

          <h3 className="mb-0 mt-3 text-base font-semibold text-[var(--text-primary)]">
            {contact.displayName || contact.phoneE164}
          </h3>

          <button
            type="button"
            onClick={() => void handleCopyPhone()}
            title="نسخ الرقم"
            className="tabular-nums mt-1 inline-flex cursor-pointer items-center gap-1 rounded px-2 py-0.5 text-xs text-[var(--text-secondary)] hover:bg-[var(--bg-subtle)]"
            dir="ltr"
          >
            <span>{contact.phoneE164}</span>
            <Copy16Regular />
          </button>

          {!contact.isGroup && (
            <span
              className={`mt-1.5 text-[11px] font-medium ${
                contact.isOnline
                  ? 'text-[var(--accent-primary)]'
                  : 'text-[var(--text-muted)]'
              }`}
            >
              {contact.isOnline
                ? 'متصل الآن'
                : contact.lastSeenAt > 0
                  ? `آخر ظهور: ${formatLastSeen(contact.lastSeenAt)}`
                  : 'حالة الظهور مخفية'}
            </span>
          )}

          <button
            type="button"
            disabled={refreshing}
            onClick={onRefreshProfile}
            className="mt-3 inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-hover)] disabled:opacity-50"
          >
            <ArrowSync16Regular className={refreshing ? 'animate-spin' : ''} />
            {refreshing ? 'جاري التحديث...' : 'تحديث الصورة والوصف'}
          </button>
        </div>

        {/* About / Bio */}
        <div className="rounded-xl border border-[var(--border-stroke)] bg-[var(--bg-subtle)] p-3">
          <div className="mb-1 text-[11px] font-semibold text-[var(--text-muted)]">
            {contact.isGroup ? 'وصف المجموعة' : 'الوصف (الحالة / About)'}
          </div>
          <p className="m-0 whitespace-pre-wrap text-xs leading-relaxed text-[var(--text-primary)]">
            {contact.aboutText.trim()
              ? contact.aboutText
              : 'لا يوجد وصف ظاهر (أو مخفي في إعدادات الخصوصية).'}
          </p>
        </div>

        {/* AI Automation Controls for this contact */}
        <div className="flex flex-col gap-3 rounded-xl border border-[var(--border-stroke)] bg-[var(--bg-subtle)] p-3">
          <div className="text-[11px] font-semibold text-[var(--text-muted)]">
            إعدادات المساعد الذكي لهذه المحادثة
          </div>

          <label className="flex flex-col gap-1 text-xs text-[var(--text-secondary)]">
            <span>حالة المراقبة</span>
            <select
              value={contact.filterMode}
              onChange={(e) =>
                onUpdateConfig(
                  e.target.value as FilterMode,
                  contact.customPromptId
                )
              }
              className="cursor-pointer rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-surface)] px-2.5 py-1.5 text-xs text-[var(--text-primary)] outline-none"
            >
              <option value="DEFAULT">عادي (حسب السياسة)</option>
              <option value="WHITELIST">دائماً مراقب</option>
              <option value="BLACKLIST">متجاهل</option>
            </select>
          </label>

          <label className="flex flex-col gap-1 text-xs text-[var(--text-secondary)]">
            <span>قالب System Prompt</span>
            <select
              value={contact.customPromptId ?? ''}
              onChange={(e) =>
                onUpdateConfig(
                  contact.filterMode,
                  e.target.value ? Number(e.target.value) : null
                )
              }
              className="cursor-pointer rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-surface)] px-2.5 py-1.5 text-xs text-[var(--text-primary)] outline-none"
            >
              <option value="">القالب الافتراضي</option>
              {prompts.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.title}
                </option>
              ))}
            </select>
          </label>
        </div>
      </div>
    </aside>
  );
}
