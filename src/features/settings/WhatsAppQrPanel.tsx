import { QRCodeSVG } from 'qrcode.react';
import {
  ArrowSync20Regular,
  CheckmarkCircle24Filled,
  PlugConnected20Regular,
  PlugDisconnected20Regular,
  QrCode24Regular,
} from '@fluentui/react-icons';
import { confirmDanger, showToast } from '../../components/FluentAlert';
import { extractErrorMessage, tauriApi } from '../../services/tauriApi';
import type { WaConnectionStatus } from '../../types/api';

interface WhatsAppQrPanelProps {
  status?: WaConnectionStatus;
  onChanged: () => void;
}

export function WhatsAppQrPanel({ status, onChanged }: WhatsAppQrPanelProps) {
  const state = status?.state ?? 'disconnected';

  const handleConnect = async () => {
    try {
      await tauriApi.waConnect();
      onChanged();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleDisconnect = async () => {
    try {
      await tauriApi.waDisconnect();
      showToast('info', 'تم فصل الاتصال مؤقتاً');
      onChanged();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleSync = async () => {
    try {
      const count = await tauriApi.waSyncNow();
      showToast('success', `تمت مزامنة ${count} جهة اتصال ومحادثة`);
      onChanged();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  const handleLogout = async () => {
    const ok = await confirmDanger(
      'تسجيل خروج وفصل الجلسة؟',
      'سيتم مسح جلسة واتساب المحفوظة وستحتاج لمسح رمز QR مرة أخرى.',
      'نعم، تسجيل الخروج'
    );
    if (!ok) return;
    try {
      await tauriApi.waLogout();
      showToast('info', 'تم تسجيل الخروج بنجاح');
      onChanged();
    } catch (err) {
      showToast('error', extractErrorMessage(err));
    }
  };

  return (
    <div className="rounded-xl border border-[var(--border-stroke)] bg-[var(--bg-surface)] p-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <div className="flex h-10 w-10 items-center justify-center rounded-lg bg-[var(--accent-info-bg)] text-[var(--accent-info)]">
            {state === 'connected' ? (
              <CheckmarkCircle24Filled className="text-[var(--accent-primary)]" />
            ) : (
              <QrCode24Regular />
            )}
          </div>
          <div>
            <h2 className="m-0 text-sm font-semibold text-[var(--text-primary)]">
              حالة ربط واتساب
            </h2>
            <p className="m-0 mt-0.5 text-xs text-[var(--text-secondary)]">
              {state === 'connected' &&
                `متصل بنجاح ${status?.pushName ? `— ${status.pushName}` : ''}`}
              {state === 'qr_ready' && 'امسح رمز QR من هاتفك (الأجهزة المرتبطة)'}
              {state === 'connecting' && 'جاري الاتصال بخوادم واتساب...'}
              {state === 'disconnected' && 'غير متصل — اضغط ربط لعرض رمز QR'}
              {state === 'error' && (status?.lastError || 'حدث خطأ في الاتصال')}
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2">
          {state !== 'connected' ? (
            <button
              type="button"
              onClick={() => void handleConnect()}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-primary)] px-4 py-2 text-xs font-semibold text-white hover:bg-[var(--accent-primary-hover)]"
            >
              <PlugConnected20Regular />
              بدء الربط (QR)
            </button>
          ) : (
            <>
              <button
                type="button"
                onClick={() => void handleSync()}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-primary)] px-3 py-2 text-xs font-semibold text-white hover:bg-[var(--accent-primary-hover)]"
              >
                <ArrowSync20Regular />
                مزامنة المحادثات
              </button>
              <button
                type="button"
                onClick={() => void handleDisconnect()}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-2 text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-hover)]"
              >
                <PlugDisconnected20Regular />
                فصل مؤقت
              </button>
              <button
                type="button"
                onClick={() => void handleLogout()}
                className="cursor-pointer rounded-lg px-3 py-2 text-xs font-medium text-[var(--accent-danger)] hover:bg-[var(--accent-danger-bg)]"
              >
                تسجيل خروج
              </button>
            </>
          )}
        </div>
      </div>

      {state === 'qr_ready' && status?.qrData && (
        <div className="mt-4 flex flex-col items-center rounded-xl border border-[var(--border-stroke)] bg-white p-5">
          <QRCodeSVG value={status.qrData} size={220} level="M" />
          <p className="mb-0 mt-3 text-xs font-medium text-neutral-700">
            افتح واتساب على هاتفك ← الأجهزة المرتبطة ← ربط جهاز
          </p>
        </div>
      )}
    </div>
  );
}
