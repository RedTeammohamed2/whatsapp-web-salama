import Swal from 'sweetalert2';

const baseModal = Swal.mixin({
  buttonsStyling: false,
  reverseButtons: true,
  customClass: {
    popup: 'fluent-swal-popup',
    title: 'fluent-swal-title',
    htmlContainer: 'fluent-swal-html',
    confirmButton: 'fluent-swal-confirm',
    cancelButton: 'fluent-swal-cancel',
  },
});

const baseDangerModal = Swal.mixin({
  buttonsStyling: false,
  reverseButtons: true,
  customClass: {
    popup: 'fluent-swal-popup',
    title: 'fluent-swal-title',
    htmlContainer: 'fluent-swal-html',
    confirmButton: 'fluent-swal-danger',
    cancelButton: 'fluent-swal-cancel',
  },
});

const baseToast = Swal.mixin({
  toast: true,
  position: 'top-start',
  showConfirmButton: false,
  timer: 3000,
  timerProgressBar: true,
  customClass: {
    popup: 'fluent-swal-toast',
  },
});

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

export async function confirmSendReply(
  contactName: string,
  contactPhone: string,
  replyText: string
): Promise<boolean> {
  const result = await baseModal.fire({
    icon: 'question',
    title: 'تأكيد إرسال الرد للعميل؟',
    html: `
      <div style="text-align:right;margin-top:8px;">
        <div style="font-size:13px;color:var(--text-secondary);margin-bottom:8px;">
          المستلم: <strong style="color:var(--text-primary);">${escapeHtml(contactName)}</strong>
          <span class="tabular-nums" dir="ltr" style="margin-right:6px;">(${escapeHtml(contactPhone)})</span>
        </div>
        <div style="background:var(--bg-subtle);border:1px solid var(--border-stroke);border-radius:8px;padding:12px;color:var(--text-primary);white-space:pre-wrap;">
          ${escapeHtml(replyText)}
        </div>
      </div>
    `,
    showCancelButton: true,
    confirmButtonText: 'نعم، اعتمد وأرسل الآن',
    cancelButtonText: 'إلغاء ومراجعة',
  });
  return result.isConfirmed;
}

export async function confirmRejectDraft(shortCode: string): Promise<boolean> {
  const result = await baseDangerModal.fire({
    icon: 'warning',
    title: 'تجاهل الرد المقترح؟',
    text: `لن يتم إرسال أي رسالة للعميل بخصوص الطلب ${shortCode}.`,
    showCancelButton: true,
    confirmButtonText: 'نعم، رفض المسودة',
    cancelButtonText: 'تراجع',
  });
  return result.isConfirmed;
}

export async function confirmDanger(
  title: string,
  text: string,
  confirmText: string
): Promise<boolean> {
  const result = await baseDangerModal.fire({
    icon: 'warning',
    title,
    text,
    showCancelButton: true,
    confirmButtonText: confirmText,
    cancelButtonText: 'إلغاء',
  });
  return result.isConfirmed;
}

export function showToast(
  icon: 'success' | 'error' | 'info' | 'warning',
  title: string
): void {
  void baseToast.fire({ icon, title });
}
