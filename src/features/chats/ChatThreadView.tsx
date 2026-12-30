import { useEffect, useRef, useState } from 'react';
import {
  ArrowSync16Regular,
  Chat24Regular,
  Sparkle16Regular,
  Warning16Regular,
} from '@fluentui/react-icons';
import { InstinctAssistantCard } from '../approvals/InstinctAssistantCard';
import { ChatComposer } from './ChatComposer';
import { confirmSendReply } from '../../components/FluentAlert';
import type {
  ApprovalItemView,
  ChatMessage,
  ContactSummary,
  FilterMode,
  SystemPrompt,
} from '../../types/api';

interface ChatThreadViewProps {
  contact: ContactSummary | null;
  messages: ChatMessage[];
  messagePage: number;
  messageTotalPages: number;
  pendingApprovals: ApprovalItemView[];
  prompts: SystemPrompt[];
  confirmBeforeSend: boolean;
  summarizing: boolean;
  onMessagePageChange: (page: number) => void;
  onApprove: (id: number, editedReply?: string) => Promise<void>;
  onReject: (id: number) => Promise<void>;
  onRetryFailed: (id: number) => Promise<void>;
  onClarify: (id: number) => Promise<string>;
  onRegenerate: (id: number) => Promise<void>;
  onSummarizeNow: () => Promise<void>;
  onSendManual: (text: string) => Promise<void>;
  onUpdateContactConfig: (
    filterMode: FilterMode,
    customPromptId: number | null
  ) => Promise<void>;
}

function formatMsgTime(unixSec: number): string {
  return new Date(unixSec * 1000).toLocaleTimeString('ar-EG', {
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function ChatThreadView({
  contact,
  messages,
  messagePage,
  messageTotalPages,
  pendingApprovals,
  prompts,
  confirmBeforeSend,
  summarizing,
  onMessagePageChange,
  onApprove,
  onReject,
  onRetryFailed,
  onClarify,
  onRegenerate,
  onSummarizeNow,
  onSendManual,
  onUpdateContactConfig,
}: ChatThreadViewProps) {
  const [composerText, setComposerText] = useState('');
  const [editingApproval, setEditingApproval] = useState<{
    id: number;
    code: string;
  } | null>(null);
  const [sending, setSending] = useState(false);
  const bottomRef = useRef<HTMLDivElement | null>(null);

  // Clear draft editor state whenever the user switches to a different contact.
  useEffect(() => {
    setComposerText('');
    setEditingApproval(null);
  }, [contact?.id]);

  // Keep latest messages scrolled into view on page 1.
  useEffect(() => {
    if (messagePage === 1 && typeof bottomRef.current?.scrollIntoView === 'function') {
      bottomRef.current.scrollIntoView({ behavior: 'smooth' });
    }
  }, [contact?.id, messages.length, messagePage]);

  if (!contact) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center bg-[var(--bg-mica)] text-center">
        <div className="mb-3 flex h-14 w-14 items-center justify-center rounded-2xl bg-[var(--bg-surface)] text-[var(--accent-primary)]">
          <Chat24Regular />
        </div>
        <h2 className="m-0 text-base font-semibold text-[var(--text-primary)]">
          اختر محادثة للبدء
        </h2>
        <p className="mt-1.5 max-w-sm text-xs leading-relaxed text-[var(--text-secondary)]">
          كل الرسائل والمحادثات المتزامنة ستظهر هنا ببساطة واتساب، مع ملخص ذكي وردود مقترحة تنتظر موافقتك قبل الإرسال.
        </p>
      </div>
    );
  }

  const latestPending = pendingApprovals.find((a) => a.status === 'PENDING');
  const latestFailed = !latestPending
    ? pendingApprovals.find((a) => a.status === 'FAILED')
    : undefined;

  const handleSubmit = async () => {
    const trimmed = composerText.trim();
    if (!trimmed) return;

    setSending(true);
    try {
      if (editingApproval) {
        if (confirmBeforeSend) {
          const ok = await confirmSendReply(
            contact.displayName || contact.phoneE164,
            contact.phoneE164,
            trimmed
          );
          if (!ok) return;
        }
        await onApprove(editingApproval.id, trimmed);
        setEditingApproval(null);
        setComposerText('');
      } else {
        await onSendManual(trimmed);
        setComposerText('');
      }
    } finally {
      setSending(false);
    }
  };

  return (
    <section className="flex min-w-0 flex-1 flex-col bg-[var(--bg-mica)]">
      {/* Clean WhatsApp Chat Header */}
      <header className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border-stroke)] bg-[var(--bg-surface)] px-4 py-2.5">
        <div className="flex min-w-0 items-center gap-3">
          <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[var(--accent-info-bg)] text-sm font-semibold text-[var(--accent-info)]">
            {(contact.displayName || contact.phoneE164).charAt(0)}
          </div>
          <div className="min-w-0">
            <h2 className="m-0 truncate text-sm font-semibold text-[var(--text-primary)]">
              {contact.displayName || contact.phoneE164}
            </h2>
            <span
              className="tabular-nums block text-xs text-[var(--text-secondary)]"
              dir="ltr"
            >
              {contact.phoneE164}
            </span>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            disabled={summarizing || messages.length === 0}
            onClick={() => void onSummarizeNow()}
            title="تلخيص آخر رسائل المحادثة وتجهيز رد مقترح الآن"
            className="inline-flex cursor-pointer items-center gap-1 rounded-lg bg-[var(--accent-info-bg)] px-2.5 py-1 text-xs font-medium text-[var(--accent-info)] transition-colors hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-40"
          >
            <Sparkle16Regular />
            <span>{summarizing ? 'جاري التلخيص...' : 'لخّص وجهّز رد'}</span>
          </button>

          <select
            aria-label="قالب System Prompt للعميل"
            value={contact.customPromptId ?? ''}
            onChange={(e) => {
              const val = e.target.value ? Number(e.target.value) : null;
              void onUpdateContactConfig(contact.filterMode, val);
            }}
            className="max-w-40 cursor-pointer rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-2 py-1 text-xs text-[var(--text-primary)] outline-none"
          >
            <option value="">القالب الافتراضي</option>
            {prompts.map((p) => (
              <option key={p.id} value={p.id}>
                {p.title}
              </option>
            ))}
          </select>

          <select
            aria-label="حالة مراقبة العميل"
            value={contact.filterMode}
            onChange={(e) =>
              void onUpdateContactConfig(
                e.target.value as FilterMode,
                contact.customPromptId
              )
            }
            className="cursor-pointer rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-2.5 py-1 text-xs text-[var(--text-primary)] outline-none"
          >
            <option value="DEFAULT">عادي (حسب السياسة)</option>
            <option value="WHITELIST">دائماً مراقب</option>
            <option value="BLACKLIST">متجاهل</option>
          </select>
        </div>
      </header>

      {/* Messages Timeline */}
      <div className="flex flex-1 flex-col gap-2 overflow-y-auto px-4 py-4">
        {messageTotalPages > 1 && (
          <div className="mb-2 flex items-center justify-center gap-2 text-xs">
            <button
              type="button"
              disabled={messagePage >= messageTotalPages}
              onClick={() => onMessagePageChange(messagePage + 1)}
              className="cursor-pointer rounded-full border border-[var(--border-stroke)] bg-[var(--bg-surface)] px-3 py-1 text-[var(--text-secondary)] hover:bg-[var(--bg-hover)] disabled:opacity-40"
            >
              رسائل أقدم
            </button>
            <span className="tabular-nums text-[var(--text-muted)]">
              صفحة {messagePage} / {messageTotalPages}
            </span>
            <button
              type="button"
              disabled={messagePage <= 1}
              onClick={() => onMessagePageChange(messagePage - 1)}
              className="cursor-pointer rounded-full border border-[var(--border-stroke)] bg-[var(--bg-surface)] px-3 py-1 text-[var(--text-secondary)] hover:bg-[var(--bg-hover)] disabled:opacity-40"
            >
              الأحدث
            </button>
          </div>
        )}

        {messages.map((m) => {
          const isOut = m.direction === 'OUT';
          return (
            <div
              key={m.id}
              className={`flex ${isOut ? 'justify-start' : 'justify-end'}`}
            >
              <div
                className={`max-w-[75%] rounded-2xl px-3.5 py-2 text-sm leading-relaxed shadow-xs ${
                  isOut
                    ? 'rounded-ss-sm bg-[var(--bg-bubble-out)] text-[var(--text-primary)]'
                    : 'rounded-se-sm bg-[var(--bg-bubble-in)] text-[var(--text-primary)]'
                }`}
              >
                <p className="m-0 whitespace-pre-wrap">{m.body}</p>
                <span className="tabular-nums mt-1 block text-end text-[10px] text-[var(--text-muted)]">
                  {formatMsgTime(m.timestamp)}
                </span>
              </div>
            </div>
          );
        })}

        {messages.length === 0 && (
          <div className="m-auto max-w-xs text-center text-xs leading-relaxed text-[var(--text-muted)]">
            لا توجد رسائل محفوظة في هذه المحادثة بعد. أرسل رسالة يدوية من الأسفل أو ستظهر الرسائل الواردة تلقائياً فور وصولها.
          </div>
        )}
        <div ref={bottomRef} />
      </div>

      {/* Inline Instinct Assistant Card */}
      {latestPending && (
        <InstinctAssistantCard
          key={latestPending.id}
          item={latestPending}
          confirmBeforeSend={confirmBeforeSend}
          onApprove={onApprove}
          onReject={onReject}
          onEdit={(reply, id) => {
            setEditingApproval({ id, code: latestPending.shortCode });
            setComposerText(reply);
          }}
          onClarify={onClarify}
          onRegenerate={onRegenerate}
        />
      )}

      {/* Failed Send Recovery Strip */}
      {latestFailed && (
        <div className="mx-3 mb-2 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-[var(--accent-danger)]/35 bg-[var(--accent-danger-bg)] px-3.5 py-2.5 text-xs">
          <div className="flex items-center gap-2 text-[var(--accent-danger)]">
            <Warning16Regular className="shrink-0" />
            <span>
              فشل إرسال الرد ({latestFailed.shortCode}):{' '}
              {latestFailed.errorMessage || 'تحقق من اتصال واتساب'}
            </span>
          </div>
          <button
            type="button"
            onClick={() => void onRetryFailed(latestFailed.id)}
            className="inline-flex cursor-pointer items-center gap-1 rounded-lg bg-[var(--accent-danger)] px-3 py-1 font-semibold text-white hover:opacity-90"
          >
            <ArrowSync16Regular />
            إعادة المحاولة
          </button>
        </div>
      )}

      {/* Familiar WhatsApp Bottom Composer */}
      <ChatComposer
        value={composerText}
        editingApprovalCode={editingApproval?.code ?? null}
        sending={sending}
        onChange={setComposerText}
        onCancelEdit={() => setEditingApproval(null)}
        onSubmit={() => void handleSubmit()}
      />
    </section>
  );
}
