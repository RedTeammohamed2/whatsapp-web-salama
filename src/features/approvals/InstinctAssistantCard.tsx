import { useState } from 'react';
import {
  ArrowSync16Regular,
  Checkmark16Filled,
  Dismiss16Regular,
  Edit16Regular,
  Lightbulb16Regular,
  Send16Filled,
  Sparkle16Filled,
} from '@fluentui/react-icons';
import { confirmRejectDraft, confirmSendReply } from '../../components/FluentAlert';
import type { ApprovalItemView } from '../../types/api';

interface InstinctAssistantCardProps {
  item: ApprovalItemView;
  confirmBeforeSend: boolean;
  onApprove: (id: number, editedReply?: string) => Promise<void>;
  onReject: (id: number) => Promise<void>;
  onEdit: (suggestedReply: string, approvalId: number) => void;
  onClarify: (id: number) => Promise<string>;
  onRegenerate: (id: number) => Promise<void>;
}

const providerLabels: Record<string, string> = {
  gemini: 'Gemini',
  openai: 'ChatGPT',
  deepseek: 'DeepSeek',
};

export function InstinctAssistantCard({
  item,
  confirmBeforeSend,
  onApprove,
  onReject,
  onEdit,
  onClarify,
  onRegenerate,
}: InstinctAssistantCardProps) {
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [clarification, setClarification] = useState<string | null>(null);

  const handleApprove = async () => {
    if (confirmBeforeSend) {
      const ok = await confirmSendReply(
        item.contactName,
        item.contactPhone,
        item.suggestedReply
      );
      if (!ok) return;
    }
    setBusyAction('approve');
    try {
      await onApprove(item.id, item.suggestedReply);
    } finally {
      setBusyAction(null);
    }
  };

  const handleReject = async () => {
    const ok = await confirmRejectDraft(item.shortCode);
    if (!ok) return;
    setBusyAction('reject');
    try {
      await onReject(item.id);
    } finally {
      setBusyAction(null);
    }
  };

  const handleClarify = async () => {
    setBusyAction('clarify');
    try {
      const text = await onClarify(item.id);
      setClarification(text);
    } finally {
      setBusyAction(null);
    }
  };

  const handleRegenerate = async () => {
    setBusyAction('regenerate');
    try {
      await onRegenerate(item.id);
    } finally {
      setBusyAction(null);
    }
  };

  return (
    <div className="mx-3 mb-2 rounded-xl border border-[var(--border-stroke)] bg-[var(--bg-surface)] p-3.5 shadow-sm">
      {/* Compact Header */}
      <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-1.5 text-xs font-semibold text-[var(--accent-info)]">
          <Sparkle16Filled />
          <span>مساعد سلامة</span>
          <span className="tabular-nums rounded bg-[var(--accent-info-bg)] px-1.5 py-0.5 text-[11px]">
            {item.shortCode}
          </span>
          <span className="text-[11px] font-normal text-[var(--text-muted)]">
            {providerLabels[item.aiProvider] ?? item.aiProvider}
          </span>
        </div>

        {item.summaryWaMsgId && (
          <span className="inline-flex items-center gap-1 rounded-full bg-emerald-500/12 px-2 py-0.5 text-[11px] font-medium text-[var(--accent-primary)]">
            <Checkmark16Filled />
            تم إرسال الملخص لرقمك
          </span>
        )}
      </div>

      {/* Quick Summary */}
      <div className="mb-2.5 text-[13px] leading-relaxed text-[var(--text-secondary)]">
        <span className="font-medium text-[var(--text-primary)]">الملخص: </span>
        {item.summaryText}
      </div>

      {/* Suggested Reply Bubble */}
      <div className="mb-3 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-[13px] leading-relaxed text-[var(--text-primary)]">
        <div className="mb-1 text-[11px] font-medium text-[var(--text-muted)]">
          الرد المقترح (لن يُرسل إلا بموافقتك):
        </div>
        <p className="m-0 whitespace-pre-wrap">{item.suggestedReply}</p>
      </div>

      {/* Inline AI Clarification Box */}
      {clarification && (
        <div className="mb-3 rounded-lg border border-[var(--accent-info)]/30 bg-[var(--accent-info-bg)] px-3 py-2 text-[12.5px] leading-relaxed text-[var(--text-primary)]">
          <div className="mb-1 flex items-center gap-1 text-[11px] font-semibold text-[var(--accent-info)]">
            <Lightbulb16Regular />
            توضيح إضافي (لك أنت فقط)
          </div>
          <p className="m-0 whitespace-pre-wrap">{clarification}</p>
        </div>
      )}

      {/* Action Buttons */}
      <div className="flex flex-wrap items-center gap-2">
        <button
          type="button"
          disabled={busyAction !== null}
          onClick={handleApprove}
          className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-primary)] px-3.5 py-1.5 text-xs font-semibold text-white transition-colors hover:bg-[var(--accent-primary-hover)] disabled:opacity-50"
        >
          <Send16Filled />
          {busyAction === 'approve' ? 'جاري الإرسال...' : 'اعتماد وإرسال'}
        </button>

        <button
          type="button"
          disabled={busyAction !== null}
          onClick={handleClarify}
          className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-hover)] disabled:opacity-50"
        >
          <Lightbulb16Regular />
          {busyAction === 'clarify' ? 'جاري التوضيح...' : 'توضيح أكتر'}
        </button>

        <button
          type="button"
          disabled={busyAction !== null}
          onClick={handleRegenerate}
          className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-hover)] disabled:opacity-50"
        >
          <ArrowSync16Regular />
          {busyAction === 'regenerate' ? 'جاري الصياغة...' : 'إعادة صياغة'}
        </button>

        <button
          type="button"
          disabled={busyAction !== null}
          onClick={() => onEdit(item.suggestedReply, item.id)}
          className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-hover)] disabled:opacity-50"
        >
          <Edit16Regular />
          تعديل
        </button>

        <button
          type="button"
          disabled={busyAction !== null}
          onClick={handleReject}
          className="ms-auto inline-flex cursor-pointer items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-[var(--accent-danger)] transition-colors hover:bg-[var(--accent-danger-bg)] disabled:opacity-50"
        >
          <Dismiss16Regular />
          رفض
        </button>
      </div>
    </div>
  );
}
