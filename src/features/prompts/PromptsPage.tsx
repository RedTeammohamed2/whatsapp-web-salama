import { useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import {
  Add20Regular,
  Delete20Regular,
  Play20Regular,
  Save20Regular,
  Sparkle20Filled,
  Star20Filled,
} from '@fluentui/react-icons';
import { extractErrorMessage, tauriApi } from '../../services/tauriApi';
import { confirmDanger, showToast } from '../../components/FluentAlert';
import type { PromptTestResult, SystemPrompt } from '../../types/api';

export function PromptsPage() {
  const queryClient = useQueryClient();
  const promptsQuery = useQuery({
    queryKey: ['prompts'],
    queryFn: tauriApi.listPrompts,
  });

  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [title, setTitle] = useState('');
  const [category, setCategory] = useState('عام');
  const [tone, setTone] = useState('احترافي وودود');
  const [promptBody, setPromptBody] = useState('');
  const [isDefault, setIsDefault] = useState(false);

  const [sampleMsg, setSampleMsg] = useState('السلام عليكم، ممكن أعرف الأسعار والمواعيد المتاحة؟');
  const [testResult, setTestResult] = useState<PromptTestResult | null>(null);
  const [testing, setTesting] = useState(false);

  const loadPrompt = (p: SystemPrompt) => {
    setSelectedId(p.id);
    setTitle(p.title);
    setCategory(p.category);
    setTone(p.tone);
    setPromptBody(p.promptBody);
    setIsDefault(p.isDefault);
    setTestResult(null);
  };

  const resetForNew = () => {
    setSelectedId(null);
    setTitle('');
    setCategory('مبيعات');
    setTone('احترافي وودود');
    setPromptBody('');
    setIsDefault(false);
    setTestResult(null);
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!title.trim() || !promptBody.trim()) {
      showToast('warning', 'أدخل عنوان القالب ونص الـ System Prompt');
      return;
    }
    try {
      const saved = await tauriApi.savePrompt({
        id: selectedId,
        title,
        category,
        promptBody,
        tone,
        isDefault,
        isActive: true,
      });
      setSelectedId(saved.id);
      void queryClient.invalidateQueries({ queryKey: ['prompts'] });
      showToast('success', 'تم حفظ القالب بنجاح');
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleDelete = async (p: SystemPrompt) => {
    const ok = await confirmDanger(
      'حذف القالب؟',
      `هل أنت متأكد من حذف قالب "${p.title}"؟`,
      'حذف'
    );
    if (!ok) return;
    try {
      await tauriApi.deletePrompt(p.id);
      if (selectedId === p.id) resetForNew();
      void queryClient.invalidateQueries({ queryKey: ['prompts'] });
      showToast('info', 'تم حذف القالب');
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleTest = async () => {
    if (!promptBody.trim() || !sampleMsg.trim()) return;
    setTesting(true);
    try {
      const res = await tauriApi.testPrompt(promptBody, tone, sampleMsg);
      setTestResult(res);
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    } finally {
      setTesting(false);
    }
  };

  return (
    <div className="flex h-full min-w-0 flex-1 overflow-hidden bg-[var(--bg-mica)]">
      {/* Prompts list */}
      <aside className="flex h-full w-72 shrink-0 flex-col border-e border-[var(--border-stroke)] bg-[var(--bg-surface)]">
        <div className="flex items-center justify-between border-b border-[var(--border-stroke)] px-4 py-3">
          <h1 className="m-0 text-base font-semibold text-[var(--text-primary)]">
            System Prompts
          </h1>
          <button
            type="button"
            onClick={resetForNew}
            className="inline-flex cursor-pointer items-center gap-1 rounded-lg bg-[var(--accent-primary)] px-2.5 py-1.5 text-xs font-semibold text-white hover:bg-[var(--accent-primary-hover)]"
          >
            <Add20Regular />
            جديد
          </button>
        </div>

        <div className="flex-1 overflow-y-auto p-2">
          {promptsQuery.data?.map((p) => (
            <button
              key={p.id}
              type="button"
              onClick={() => loadPrompt(p)}
              className={`mb-1 flex w-full cursor-pointer items-start justify-between gap-2 rounded-lg px-3 py-2.5 text-start transition-colors ${
                selectedId === p.id
                  ? 'bg-[var(--bg-hover)]'
                  : 'hover:bg-[var(--bg-subtle)]'
              }`}
            >
              <div className="min-w-0">
                <div className="flex items-center gap-1.5 text-sm font-medium text-[var(--text-primary)]">
                  <span className="truncate">{p.title}</span>
                  {p.isDefault && (
                    <Star20Filled className="h-3.5 w-3.5 shrink-0 text-amber-400" />
                  )}
                </div>
                <span className="mt-0.5 block text-[11px] text-[var(--text-secondary)]">
                  {p.category} · {p.tone}
                </span>
              </div>
              {!p.isDefault && (
                <span
                  role="button"
                  tabIndex={0}
                  aria-label="حذف القالب"
                  onClick={(e) => {
                    e.stopPropagation();
                    void handleDelete(p);
                  }}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                      e.stopPropagation();
                      void handleDelete(p);
                    }
                  }}
                  className="rounded p-1 text-[var(--text-muted)] hover:bg-[var(--accent-danger-bg)] hover:text-[var(--accent-danger)]"
                >
                  <Delete20Regular />
                </span>
              )}
            </button>
          ))}
        </div>
      </aside>

      {/* Editor + Live Tester */}
      <div className="flex-1 overflow-y-auto p-6">
        <form
          onSubmit={(e) => void handleSave(e)}
          className="mx-auto flex max-w-2xl flex-col gap-4"
        >
          <div className="rounded-xl border border-[var(--border-stroke)] bg-[var(--bg-surface)] p-5">
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
              <label className="flex flex-col gap-1 text-xs text-[var(--text-secondary)] sm:col-span-2">
                <span>عنوان القالب</span>
                <input
                  value={title}
                  onChange={(e) => setTitle(e.target.value)}
                  placeholder="مثال: ردود المبيعات والأسعار"
                  className="rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
                />
              </label>
              <label className="flex flex-col gap-1 text-xs text-[var(--text-secondary)]">
                <span>التصنيف</span>
                <input
                  value={category}
                  onChange={(e) => setCategory(e.target.value)}
                  className="rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
                />
              </label>
            </div>

            <label className="mt-3 flex flex-col gap-1 text-xs text-[var(--text-secondary)]">
              <span>نبرة الرد</span>
              <input
                value={tone}
                onChange={(e) => setTone(e.target.value)}
                placeholder="مثال: احترافي وودود باللهجة المصرية"
                className="rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
              />
            </label>

            <label className="mt-3 flex flex-col gap-1 text-xs text-[var(--text-secondary)]">
              <span>تعليمات الـ System Prompt</span>
              <textarea
                rows={7}
                value={promptBody}
                onChange={(e) => setPromptBody(e.target.value)}
                placeholder="اكتب هنا القواعد اللي عايز الذكاء الاصطناعي يلتزم بيها عند تجهيز الرد..."
                className="resize-y rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] p-3 text-sm leading-relaxed text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
              />
            </label>

            <div className="mt-3 flex flex-wrap items-center justify-between gap-3">
              <label className="flex cursor-pointer items-center gap-2 text-xs text-[var(--text-primary)]">
                <input
                  type="checkbox"
                  checked={isDefault}
                  onChange={(e) => setIsDefault(e.target.checked)}
                />
                <span>استخدام هذا القالب كافتراضي لجميع المحادثات</span>
              </label>

              <button
                type="submit"
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-primary)] px-4 py-2 text-xs font-semibold text-white hover:bg-[var(--accent-primary-hover)]"
              >
                <Save20Regular />
                حفظ القالب
              </button>
            </div>
          </div>

          {/* Quick Test Sandbox */}
          <div className="rounded-xl border border-[var(--border-stroke)] bg-[var(--bg-surface)] p-5">
            <div className="mb-2 flex items-center gap-1.5 text-sm font-semibold text-[var(--accent-info)]">
              <Sparkle20Filled />
              <span>تجربة القالب قبل الاعتماد</span>
            </div>
            <div className="flex gap-2">
              <input
                value={sampleMsg}
                onChange={(e) => setSampleMsg(e.target.value)}
                placeholder="اكتب رسالة عميل تجريبية..."
                className="flex-1 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-xs text-[var(--text-primary)] outline-none"
              />
              <button
                type="button"
                disabled={testing}
                onClick={() => void handleTest()}
                className="inline-flex cursor-pointer items-center gap-1 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3.5 py-2 text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-hover)] disabled:opacity-50"
              >
                <Play20Regular />
                {testing ? 'جاري الاختبار...' : 'اختبر'}
              </button>
            </div>

            {testResult && (
              <div className="mt-3 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] p-3 text-xs leading-relaxed">
                <div className="mb-1 text-[var(--text-secondary)]">
                  <strong className="text-[var(--text-primary)]">الملخص: </strong>
                  {testResult.summaryText}
                </div>
                <div className="text-[var(--text-primary)]">
                  <strong>الرد المقترح: </strong>
                  {testResult.suggestedReply}
                </div>
              </div>
            )}
          </div>
        </form>
      </div>
    </div>
  );
}
