import { Dismiss16Regular, Send20Filled } from '@fluentui/react-icons';

interface ChatComposerProps {
  value: string;
  editingApprovalCode: string | null;
  sending: boolean;
  onChange: (value: string) => void;
  onCancelEdit: () => void;
  onSubmit: () => void;
}

export function ChatComposer({
  value,
  editingApprovalCode,
  sending,
  onChange,
  onCancelEdit,
  onSubmit,
}: ChatComposerProps) {
  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        if (value.trim() && !sending) onSubmit();
      }}
      className="border-t border-[var(--border-stroke)] bg-[var(--bg-surface)] px-3 py-2.5"
    >
      {editingApprovalCode && (
        <div className="mb-2 flex items-center justify-between rounded-md bg-[var(--accent-info-bg)] px-2.5 py-1 text-xs text-[var(--accent-info)]">
          <span>تعديل رد المسودة {editingApprovalCode} — عند الإرسال سيُعتمد ويُرسل للعميل</span>
          <button
            type="button"
            onClick={onCancelEdit}
            aria-label="إلغاء التعديل"
            className="cursor-pointer rounded p-0.5 hover:bg-white/10"
          >
            <Dismiss16Regular />
          </button>
        </div>
      )}

      <div className="flex items-end gap-2">
        <textarea
          rows={1}
          value={value}
          onChange={(e) => onChange(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && !e.shiftKey) {
              e.preventDefault();
              if (value.trim() && !sending) onSubmit();
            }
          }}
          placeholder={
            editingApprovalCode
              ? 'عدّل الرد المقترح ثم اضغط إرسال...'
              : 'اكتب رسالة يدوية...'
          }
          className="max-h-28 min-h-[38px] flex-1 resize-none rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] placeholder-[var(--text-muted)] outline-none focus:border-[var(--accent-primary)]"
        />
        <button
          type="submit"
          disabled={!value.trim() || sending}
          aria-label="إرسال الرسالة"
          className="flex h-[38px] w-[38px] shrink-0 cursor-pointer items-center justify-center rounded-lg bg-[var(--accent-primary)] text-white transition-colors hover:bg-[var(--accent-primary-hover)] disabled:cursor-not-allowed disabled:opacity-40"
        >
          <Send20Filled />
        </button>
      </div>
    </form>
  );
}
