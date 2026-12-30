import { useState } from 'react';
import { Chat24Regular } from '@fluentui/react-icons';
import { InstinctAssistantCard } from '../approvals/InstinctAssistantCard';
import { ChatComposer } from './ChatComposer';
import { confirmSendReply } from '../../components/FluentAlert';
import type {
  ApprovalItemView,
  ChatMessage,
  ContactSummary,
  FilterMode,
} from '../../types/api';

interface ChatThreadViewProps {
  contact: ContactSummary | null;
  messages: ChatMessage[];
  pendingApprovals: ApprovalItemView[];
  confirmBeforeSend: boolean;
  onApprove: (id: number, editedReply?: string) => Promise<void>;
  onReject: (id: number) => Promise<void>;
  onClarify: (id: number) => Promise<string>;
  onRegenerate: (id: number) => Promise<void>;
  onSendManual: (text: string) => Promise<void>;
  onUpdateFilterMode: (filterMode: FilterMode) => Promise<void>;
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
  pendingApprovals,
  confirmBeforeSend,
  onApprove,
  onReject,
  onClarify,
  onRegenerate,
  onSendManual,
  onUpdateFilterMode,
}: ChatThreadViewProps) {
  const [composerText, setComposerText] = useState('');
  const [editingApproval, setEditingApproval] = useState<{
    id: number;
    code: string;
  } | null>(null);
  const [sending, setSending] = useState(false);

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
          كل الرسائل الواردة ستظهر هنا ببساطة واتساب، مع ملخص ذكي وردود مقترحة تنتظر موافقتك قبل الإرسال.
        </p>
      </div>
    );
  }

  const latestPending = pendingApprovals.find((a) => a.status === 'PENDING');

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
      <header className="flex items-center justify-between gap-3 border-b border-[var(--border-stroke)] bg-[var(--bg-surface)] px-4 py-2.5">
        <div className="flex min-w-0 items-center gap-3">
          <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[var(--accent-info-bg)] text-sm font-semibold text-[var(--accent-info)]">
            {(contact.displayName || contact.phoneE164).charAt(0)}
          </div>
          <div className="min-w-0">
            <h2 className="m-0 truncate text-sm font-semibold text-[var(--text-primary)]">
              {contact.displayName || contact.phoneE164}
            </h2>
            <span className="tabular-nums block text-xs text-[var(--text-secondary)]" dir="ltr">
              {contact.phoneE164}
            </span>
          </div>
        </div>

        <select
          aria-label="حالة مراقبة العميل"
          value={contact.filterMode}
          onChange={(e) => void onUpdateFilterMode(e.target.value as FilterMode)}
          className="cursor-pointer rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-2.5 py-1 text-xs text-[var(--text-primary)] outline-none"
        >
          <option value="DEFAULT">عادي (حسب السياسة)</option>
          <option value="WHITELIST">دائماً مراقب</option>
          <option value="BLACKLIST">متجاهل</option>
        </select>
      </header>

      {/* Messages Timeline */}
      <div className="flex flex-1 flex-col gap-2 overflow-y-auto px-4 py-4">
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
          <div className="m-auto text-xs text-[var(--text-muted)]">
            لا توجد رسائل مسجلة في هذه المحادثة بعد.
          </div>
        )}
      </div>

      {/* Inline Instinct Assistant Card */}
      {latestPending && (
        <InstinctAssistantCard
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
