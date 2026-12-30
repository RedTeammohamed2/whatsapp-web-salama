import { Fragment, useEffect, useMemo, useRef, useState } from 'react';
import {
  ArrowReply16Regular,
  ArrowSync16Regular,
  Chat24Regular,
  History16Regular,
  Info20Regular,
  Sparkle16Regular,
  Warning16Regular,
} from '@fluentui/react-icons';
import { ContactAvatar } from '../../components/ContactAvatar';
import { ReceiptTicks } from '../../components/ReceiptTicks';
import { InstinctAssistantCard } from '../approvals/InstinctAssistantCard';
import { ChatComposer } from './ChatComposer';
import { ContactProfilePanel } from './ContactProfilePanel';
import { confirmSendReply } from '../../components/FluentAlert';
import type { TypingState } from '../../store/uiStore';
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
  typingState?: TypingState;
  confirmBeforeSend: boolean;
  summarizing: boolean;
  loadingHistory: boolean;
  refreshingProfile: boolean;
  onMessagePageChange: (page: number) => void;
  onRequestOlderHistory: () => Promise<void>;
  onRefreshProfile: () => Promise<void>;
  onApprove: (id: number, editedReply?: string) => Promise<void>;
  onReject: (id: number) => Promise<void>;
  onRetryFailed: (id: number) => Promise<void>;
  onClarify: (id: number) => Promise<string>;
  onRegenerate: (id: number) => Promise<void>;
  onSummarizeNow: () => Promise<void>;
  onSendManual: (text: string, quotedMsgId?: string | null) => Promise<void>;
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

function formatDayLabel(unixSec: number): string {
  const d = new Date(unixSec * 1000);
  const now = new Date();
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const startOfDay = new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const diffDays = Math.round((startOfToday - startOfDay) / 86_400_000);

  if (diffDays === 0) return 'اليوم';
  if (diffDays === 1) return 'أمس';
  return d.toLocaleDateString('ar-EG', {
    year: 'numeric',
    month: 'long',
    day: 'numeric',
  });
}

function formatHeaderSubtitle(
  contact: ContactSummary,
  typingState?: TypingState
): { text: string; highlight: boolean } {
  if (typingState === 'recording') {
    return { text: 'يسجّل رسالة صوتية...', highlight: true };
  }
  if (typingState === 'composing') {
    return { text: 'جاري الكتابة...', highlight: true };
  }
  if (!contact.isGroup && contact.isOnline) {
    return { text: 'متصل الآن', highlight: true };
  }
  if (!contact.isGroup && contact.lastSeenAt > 0) {
    const t = new Date(contact.lastSeenAt * 1000).toLocaleString('ar-EG', {
      hour: '2-digit',
      minute: '2-digit',
      day: 'numeric',
      month: 'short',
    });
    return { text: `آخر ظهور ${t}`, highlight: false };
  }
  if (contact.aboutText.trim()) {
    return { text: contact.aboutText, highlight: false };
  }
  return { text: contact.phoneE164, highlight: false };
}

export function ChatThreadView({
  contact,
  messages,
  messagePage,
  messageTotalPages,
  pendingApprovals,
  prompts,
  typingState,
  confirmBeforeSend,
  summarizing,
  loadingHistory,
  refreshingProfile,
  onMessagePageChange,
  onRequestOlderHistory,
  onRefreshProfile,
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
  const [replyingTo, setReplyingTo] = useState<ChatMessage | null>(null);
  const [showProfilePanel, setShowProfilePanel] = useState(false);
  const [sending, setSending] = useState(false);
  const bottomRef = useRef<HTMLDivElement | null>(null);

  // Build quick lookup map for quoted replies inside the visible thread.
  const messageByWaId = useMemo(() => {
    const map = new Map<string, ChatMessage>();
    for (const m of messages) {
      map.set(m.waMessageId, m);
    }
    return map;
  }, [messages]);

  useEffect(() => {
    setComposerText('');
    setEditingApproval(null);
    setReplyingTo(null);
  }, [contact?.id]);

  useEffect(() => {
    if (
      messagePage === 1 &&
      typeof bottomRef.current?.scrollIntoView === 'function'
    ) {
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
          كل الرسائل والمحادثات المتزامنة ستظهر هنا ببساطة واتساب، مع الصورة والوصف وعلامات القراءة والملخص الذكي قبل الإرسال.
        </p>
      </div>
    );
  }

  const latestPending = pendingApprovals.find((a) => a.status === 'PENDING');
  const latestFailed = !latestPending
    ? pendingApprovals.find((a) => a.status === 'FAILED')
    : undefined;
  const subtitle = formatHeaderSubtitle(contact, typingState);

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
        await onSendManual(trimmed, replyingTo?.waMessageId ?? null);
        setReplyingTo(null);
        setComposerText('');
      }
    } finally {
      setSending(false);
    }
  };

  let lastDayKey = '';

  return (
    <div className="flex min-w-0 flex-1 overflow-hidden">
      <section className="flex min-w-0 flex-1 flex-col bg-[var(--bg-mica)]">
        {/* WhatsApp-Native Chat Header */}
        <header className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border-stroke)] bg-[var(--bg-surface)] px-4 py-2.5">
          <button
            type="button"
            onClick={() => setShowProfilePanel((prev) => !prev)}
            className="flex min-w-0 cursor-pointer items-center gap-3 rounded-lg bg-transparent p-0 text-start hover:opacity-90"
          >
            <ContactAvatar
              name={contact.displayName}
              phone={contact.phoneE164}
              avatarUrl={contact.avatarUrl}
              isGroup={contact.isGroup}
              isOnline={contact.isOnline}
              size="sm"
            />
            <div className="min-w-0">
              <h2 className="m-0 truncate text-sm font-semibold text-[var(--text-primary)]">
                {contact.displayName || contact.phoneE164}
              </h2>
              <span
                className={`block max-w-xs truncate text-xs ${
                  subtitle.highlight
                    ? 'font-medium text-[var(--accent-primary)]'
                    : 'text-[var(--text-secondary)]'
                }`}
              >
                {subtitle.text}
              </span>
            </div>
          </button>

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

            <button
              type="button"
              disabled={loadingHistory}
              onClick={() => void onRequestOlderHistory()}
              title="طلب جلب الرسائل الأقدم لهذه المحادثة من هاتفك"
              className="inline-flex cursor-pointer items-center gap-1 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-2.5 py-1 text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-hover)] disabled:opacity-50"
            >
              <History16Regular className={loadingHistory ? 'animate-spin' : ''} />
              <span>{loadingHistory ? 'جاري الطلب...' : 'رسائل قديمة'}</span>
            </button>

            <button
              type="button"
              aria-label="معلومات جهة الاتصال"
              title="عرض الصورة والوصف وإعدادات العميل"
              onClick={() => setShowProfilePanel((prev) => !prev)}
              className={`flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-stroke)] transition-colors ${
                showProfilePanel
                  ? 'bg-[var(--accent-info-bg)] text-[var(--accent-info)]'
                  : 'bg-[var(--bg-subtle)] text-[var(--text-secondary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]'
              }`}
            >
              <Info20Regular />
            </button>
          </div>
        </header>

        {/* Messages Timeline */}
        <div className="flex flex-1 flex-col gap-1.5 overflow-y-auto px-4 py-4">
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
            const dayKey = new Date(m.timestamp * 1000).toDateString();
            const showDateDivider = dayKey !== lastDayKey;
            lastDayKey = dayKey;
            const quotedMsg = m.quotedMsgId
              ? messageByWaId.get(m.quotedMsgId)
              : undefined;

            return (
              <Fragment key={m.id}>
                {showDateDivider && (
                  <div className="my-2 flex justify-center">
                    <span className="rounded-full border border-[var(--border-stroke)] bg-[var(--bg-surface)] px-3 py-0.5 text-[11px] font-medium text-[var(--text-secondary)]">
                      {formatDayLabel(m.timestamp)}
                    </span>
                  </div>
                )}

                <div
                  className={`group flex items-end gap-1.5 ${
                    isOut ? 'justify-start' : 'justify-end'
                  }`}
                >
                  <div
                    className={`max-w-[75%] rounded-2xl px-3.5 py-2 text-sm leading-relaxed shadow-xs ${
                      isOut
                        ? 'rounded-ss-sm bg-[var(--bg-bubble-out)] text-[var(--text-primary)]'
                        : 'rounded-se-sm bg-[var(--bg-bubble-in)] text-[var(--text-primary)]'
                    }`}
                  >
                    {quotedMsg && (
                      <div className="mb-1.5 rounded-md border-s-2 border-[var(--accent-primary)] bg-black/15 px-2 py-1 text-xs">
                        <div className="font-semibold text-[var(--accent-primary)]">
                          {quotedMsg.direction === 'OUT'
                            ? 'أنت'
                            : contact.displayName || contact.phoneE164}
                        </div>
                        <div className="line-clamp-2 text-[var(--text-secondary)]">
                          {quotedMsg.body}
                        </div>
                      </div>
                    )}

                    <p className="m-0 whitespace-pre-wrap">{m.body}</p>

                    <div className="mt-1 flex items-center justify-end gap-1">
                      <span className="tabular-nums text-[10px] text-[var(--text-muted)]">
                        {formatMsgTime(m.timestamp)}
                      </span>
                      {isOut && <ReceiptTicks status={m.receiptStatus} />}
                    </div>
                  </div>

                  <button
                    type="button"
                    title="رد على هذه الرسالة"
                    aria-label="رد على هذه الرسالة"
                    onClick={() => {
                      setEditingApproval(null);
                      setReplyingTo(m);
                    }}
                    className="mb-1 cursor-pointer rounded-full p-1 text-[var(--text-muted)] opacity-0 transition-opacity hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)] group-hover:opacity-100"
                  >
                    <ArrowReply16Regular />
                  </button>
                </div>
              </Fragment>
            );
          })}

          {messages.length === 0 && (
            <div className="m-auto flex max-w-xs flex-col items-center gap-3 text-center text-xs leading-relaxed text-[var(--text-muted)]">
              <span>
                لا توجد رسائل محفوظة في هذه المحادثة بعد. يمكنك طلب جلب الرسائل القديمة من هاتفك أو إرسال رسالة الآن.
              </span>
              <button
                type="button"
                disabled={loadingHistory}
                onClick={() => void onRequestOlderHistory()}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-surface)] px-3.5 py-1.5 text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-hover)] disabled:opacity-50"
              >
                <History16Regular className={loadingHistory ? 'animate-spin' : ''} />
                جلب الرسائل القديمة من واتساب
              </button>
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
              setReplyingTo(null);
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
          replyingTo={replyingTo}
          sending={sending}
          onChange={setComposerText}
          onCancelEdit={() => setEditingApproval(null)}
          onCancelReply={() => setReplyingTo(null)}
          onSubmit={() => void handleSubmit()}
        />
      </section>

      {/* WhatsApp Contact Info Drawer */}
      {showProfilePanel && (
        <ContactProfilePanel
          contact={contact}
          prompts={prompts}
          refreshing={refreshingProfile}
          onClose={() => setShowProfilePanel(false)}
          onRefreshProfile={() => void onRefreshProfile()}
          onUpdateConfig={(mode, promptId) =>
            void onUpdateContactConfig(mode, promptId)
          }
        />
      )}
    </div>
  );
}
