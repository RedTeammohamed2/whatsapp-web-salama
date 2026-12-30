import { Dismiss16Regular, Send20Filled } from '@fluentui/react-icons';
import type { ChatMessage } from '../../types/api';

interface ChatComposerProps {
  value: string;
  editingApprovalCode: string | null;
  replyingTo: ChatMessage | null;
  sending: boolean;
  onChange: (value: string) => void;
  onCancelEdit: () => void;
  onCancelReply: () => void;
  onSubmit: () => void;
}

export function ChatComposer({
  value,
  editingApprovalCode,
  replyingTo,
  sending,
  onChange,
  onCancelEdit,
  onCancelReply,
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
          <span>
            تعديل رد المسودة {editingApprovalCode} — عند الإرسال سيُعتمد ويُرسل للعميل
          </span>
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

      {!editingApprovalCode && replyingTo && (
        <div className="mb-2 flex items-center justify-between gap-2 rounded-md border-s-2 border-[var(--accent-primary)] bg-[var(--bg-subtle)] px-2.5 py-1.5 text-xs">
          <div className="min-w-0">
            <div className="font-semibold text-[var(--accent-primary)]">
              رد على {replyingTo.direction === 'OUT' ? 'رسالتك' : 'العميل'}
            </div>
            <div className="truncate text-[var(--text-secondary)]">
              {replyingTo.body}
            </div>
          </div>
          <button
            type="button"
            onClick={onCancelReply}
            aria-label="إلغاء الرد"
            className="shrink-0 cursor-pointer rounded p-0.5 text-[var(--text-muted)] hover:bg-white/10"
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
              : replyingTo
                ? 'اكتب ردك على الرسالة المحددة...'
                : 'اكتب رسالة...'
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
