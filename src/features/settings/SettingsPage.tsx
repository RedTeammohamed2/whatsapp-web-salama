import { useEffect, useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { Delete20Regular, Key20Regular, Save20Regular, ShieldCheckmark20Regular } from '@fluentui/react-icons';
import { WhatsAppQrPanel } from './WhatsAppQrPanel';
import { settingsSchema } from './settingsSchema';
import { extractErrorMessage, tauriApi } from '../../services/tauriApi';
import { confirmDanger, showToast } from '../../components/FluentAlert';
import { useUiStore } from '../../store/uiStore';
import type { AiProviderKind, AppSettings } from '../../types/api';

const providers: Array<{ id: AiProviderKind; label: string }> = [
  { id: 'gemini', label: 'Google Gemini' },
  { id: 'openai', label: 'OpenAI ChatGPT' },
  { id: 'deepseek', label: 'DeepSeek' },
];

export function SettingsPage() {
  const queryClient = useQueryClient();
  const setTheme = useUiStore((s) => s.setTheme);

  const settingsQuery = useQuery({
    queryKey: ['settings'],
    queryFn: tauriApi.getSettings,
  });
  const waStatusQuery = useQuery({
    queryKey: ['wa-status'],
    queryFn: tauriApi.waGetStatus,
    refetchInterval: 5000,
  });
  const keysQuery = useQuery({
    queryKey: ['api-keys'],
    queryFn: tauriApi.getAiApiKeyStatus,
  });

  const [form, setForm] = useState<AppSettings>({
    aiProvider: 'gemini',
    geminiModel: 'gemini-2.5-flash',
    openaiModel: 'gpt-4o-mini',
    deepseekModel: 'deepseek-chat',
    targetSummaryPhone: '',
    debounceWindowSecs: 12,
    ignoreGroups: true,
    filterPolicy: 'default_allow',
    confirmBeforeSend: true,
    theme: 'dark',
  });
  const [keyDrafts, setKeyDrafts] = useState<Record<AiProviderKind, string>>({
    gemini: '',
    openai: '',
    deepseek: '',
  });
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (settingsQuery.data) {
      setForm(settingsQuery.data);
    }
  }, [settingsQuery.data]);

  const handleSaveSettings = async (e: React.FormEvent) => {
    e.preventDefault();
    const cleaned = {
      ...form,
      targetSummaryPhone: form.targetSummaryPhone.replace(/\s+/g, ''),
    };
    const parsed = settingsSchema.safeParse(cleaned);
    if (!parsed.success) {
      showToast('warning', parsed.error.issues[0]?.message ?? 'راجع البيانات');
      return;
    }

    setSaving(true);
    try {
      const saved = await tauriApi.updateSettings(parsed.data);
      setTheme(saved.theme);
      void queryClient.invalidateQueries({ queryKey: ['settings'] });
      showToast('success', 'تم حفظ الإعدادات بنجاح');
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    } finally {
      setSaving(false);
    }
  };

  const handleSaveKey = async (provider: AiProviderKind) => {
    const raw = keyDrafts[provider].trim();
    if (raw.length < 10) {
      showToast('warning', 'أدخل مفتاح API صحيحاً قبل الحفظ');
      return;
    }
    try {
      await tauriApi.saveAiApiKey(provider, raw);
      setKeyDrafts((prev) => ({ ...prev, [provider]: '' }));
      void queryClient.invalidateQueries({ queryKey: ['api-keys'] });
      showToast('success', 'تم حفظ المفتاح بأمان داخل خزنة ويندوز');
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleDeleteKey = async (provider: AiProviderKind, label: string) => {
    const ok = await confirmDanger(
      `حذف مفتاح ${label}؟`,
      'سيتم مسح المفتاح من Windows Credential Manager.',
      'حذف المفتاح'
    );
    if (!ok) return;
    try {
      await tauriApi.deleteAiApiKey(provider);
      void queryClient.invalidateQueries({ queryKey: ['api-keys'] });
      showToast('info', 'تم حذف المفتاح');
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  return (
    <div className="h-full flex-1 overflow-y-auto bg-[var(--bg-mica)] p-6">
      <div className="mx-auto flex max-w-3xl flex-col gap-5">
        <div>
          <h1 className="m-0 text-xl font-semibold text-[var(--text-primary)]">
            ربط واتساب والإعدادات
          </h1>
          <p className="mb-0 mt-1 text-xs text-[var(--text-secondary)]">
            تحكم في رقم التلخيص الهدف، مزوّد الذكاء الاصطناعي، وفلاتر المراقبة.
          </p>
        </div>

        <WhatsAppQrPanel
          status={waStatusQuery.data}
          onChanged={() => void queryClient.invalidateQueries({ queryKey: ['wa-status'] })}
        />

        {/* Core Automation Settings */}
        <form
          onSubmit={(e) => void handleSaveSettings(e)}
          className="flex flex-col gap-4 rounded-xl border border-[var(--border-stroke)] bg-[var(--bg-surface)] p-5"
        >
          <h2 className="m-0 text-sm font-semibold text-[var(--text-primary)]">
            إعدادات التلخيص والمراقبة
          </h2>

          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <label className="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
              <span>رقم واتساب لاستلام الملخصات (مع كود الدولة)</span>
              <input
                type="text"
                dir="ltr"
                value={form.targetSummaryPhone}
                onChange={(e) =>
                  setForm((f) => ({ ...f, targetSummaryPhone: e.target.value }))
                }
                placeholder="+201098765412"
                className="tabular-nums rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
              />
            </label>

            <label className="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
              <span>مزوّد الذكاء الاصطناعي الافتراضي</span>
              <select
                value={form.aiProvider}
                onChange={(e) =>
                  setForm((f) => ({
                    ...f,
                    aiProvider: e.target.value as AiProviderKind,
                  }))
                }
                className="rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
              >
                {providers.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.label}
                  </option>
                ))}
              </select>
            </label>

            <label className="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
              <span>زمن تجميع الرسائل المتتالية (ثانية: 3–60)</span>
              <input
                type="number"
                min={3}
                max={60}
                value={form.debounceWindowSecs}
                onChange={(e) =>
                  setForm((f) => ({
                    ...f,
                    debounceWindowSecs: Number(e.target.value) || 12,
                  }))
                }
                className="tabular-nums rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
              />
            </label>

            <label className="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
              <span>سياسة الفلترة</span>
              <select
                value={form.filterPolicy}
                onChange={(e) =>
                  setForm((f) => ({
                    ...f,
                    filterPolicy: e.target.value as AppSettings['filterPolicy'],
                  }))
                }
                className="rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
              >
                <option value="default_allow">مراقبة الكل ما عدا المتجاهلين</option>
                <option value="whitelist_only">مراقبة القائمة المسموحة فقط</option>
              </select>
            </label>

            <label className="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
              <span>موديل Gemini</span>
              <input
                type="text"
                dir="ltr"
                value={form.geminiModel}
                onChange={(e) =>
                  setForm((f) => ({ ...f, geminiModel: e.target.value }))
                }
                placeholder="gemini-2.5-flash"
                className="rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
              />
            </label>

            <label className="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
              <span>موديل OpenAI ChatGPT</span>
              <input
                type="text"
                dir="ltr"
                value={form.openaiModel}
                onChange={(e) =>
                  setForm((f) => ({ ...f, openaiModel: e.target.value }))
                }
                placeholder="gpt-4o-mini"
                className="rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
              />
            </label>

            <label className="flex flex-col gap-1.5 text-xs text-[var(--text-secondary)]">
              <span>موديل DeepSeek</span>
              <input
                type="text"
                dir="ltr"
                value={form.deepseekModel}
                onChange={(e) =>
                  setForm((f) => ({ ...f, deepseekModel: e.target.value }))
                }
                placeholder="deepseek-chat"
                className="rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-sm text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
              />
            </label>
          </div>

          <div className="flex flex-wrap gap-5 pt-1 text-xs text-[var(--text-primary)]">
            <label className="flex cursor-pointer items-center gap-2">
              <input
                type="checkbox"
                checked={form.ignoreGroups}
                onChange={(e) =>
                  setForm((f) => ({ ...f, ignoreGroups: e.target.checked }))
                }
              />
              <span>تجاهل رسائل الجروبات تلقائياً</span>
            </label>

            <label className="flex cursor-pointer items-center gap-2">
              <input
                type="checkbox"
                checked={form.confirmBeforeSend}
                onChange={(e) =>
                  setForm((f) => ({ ...f, confirmBeforeSend: e.target.checked }))
                }
              />
              <span>عرض نافذة تأكيد SweetAlert2 قبل إرسال الرد</span>
            </label>
          </div>

          <div className="flex justify-end pt-2">
            <button
              type="submit"
              disabled={saving}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-primary)] px-5 py-2 text-xs font-semibold text-white hover:bg-[var(--accent-primary-hover)] disabled:opacity-50"
            >
              <Save20Regular />
              {saving ? 'جاري الحفظ...' : 'حفظ الإعدادات'}
            </button>
          </div>
        </form>

        {/* Secure API Keys (Windows Credential Manager) */}
        <div className="flex flex-col gap-3 rounded-xl border border-[var(--border-stroke)] bg-[var(--bg-surface)] p-5">
          <div className="flex items-center gap-2 text-sm font-semibold text-[var(--text-primary)]">
            <ShieldCheckmark20Regular className="text-[var(--accent-primary)]" />
            <span>مفاتيح الـ API (محفوظة مشفّرة في Windows Credential Manager)</span>
          </div>

          {providers.map(({ id, label }) => {
            const st = keysQuery.data?.find((k) => k.provider === id);
            return (
              <form
                key={id}
                onSubmit={(e) => {
                  e.preventDefault();
                  void handleSaveKey(id);
                }}
                className="flex flex-col gap-2 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] p-3 sm:flex-row sm:items-center"
              >
                <div className="w-40 shrink-0">
                  <div className="text-xs font-semibold text-[var(--text-primary)]">
                    {label}
                  </div>
                  <div className="tabular-nums mt-0.5 text-[11px] text-[var(--text-secondary)]" dir="ltr">
                    {st?.configured ? st.maskedKey : 'غير مضبوط'}
                  </div>
                </div>

                <input
                  type="password"
                  autoComplete="new-password"
                  dir="ltr"
                  value={keyDrafts[id]}
                  onChange={(e) =>
                    setKeyDrafts((prev) => ({ ...prev, [id]: e.target.value }))
                  }
                  placeholder={`ألصق مفتاح ${label} الجديد...`}
                  className="flex-1 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-surface)] px-3 py-1.5 text-xs text-[var(--text-primary)] outline-none focus:border-[var(--accent-primary)]"
                />

                <button
                  type="submit"
                  className="inline-flex cursor-pointer items-center justify-center gap-1 rounded-lg bg-[var(--accent-info)] px-3.5 py-1.5 text-xs font-semibold text-black hover:opacity-90"
                >
                  <Key20Regular />
                  حفظ آمن
                </button>

                {st?.configured && (
                  <button
                    type="button"
                    aria-label={`حذف مفتاح ${label}`}
                    onClick={() => void handleDeleteKey(id, label)}
                    className="inline-flex cursor-pointer items-center justify-center rounded-lg p-1.5 text-[var(--accent-danger)] hover:bg-[var(--accent-danger-bg)]"
                  >
                    <Delete20Regular />
                  </button>
                )}
              </form>
            );
          })}
        </div>
      </div>
    </div>
  );
}
