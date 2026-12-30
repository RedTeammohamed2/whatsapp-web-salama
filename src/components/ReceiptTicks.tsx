interface ReceiptTicksProps {
  status: string;
}

/**
 * WhatsApp-native delivery & read receipt ticks:
 * - SENT: single gray tick
 * - DELIVERED: double gray ticks
 * - READ / PLAYED: double bright blue ticks (#53bdeb)
 */
export function ReceiptTicks({ status }: ReceiptTicksProps) {
  const normalized = (status || 'SENT').toUpperCase();
  const isRead = normalized === 'READ' || normalized === 'PLAYED';
  const isDelivered = normalized === 'DELIVERED' || isRead;

  const title = isRead
    ? 'تمت القراءة'
    : isDelivered
      ? 'تم الاستلام'
      : 'تم الإرسال';

  const color = isRead ? '#53bdeb' : 'var(--text-muted)';

  return (
    <span
      title={title}
      aria-label={title}
      className="inline-flex shrink-0 items-center"
      style={{ color }}
    >
      {isDelivered ? (
        <svg
          width="15"
          height="11"
          viewBox="0 0 16 11"
          fill="none"
          aria-hidden="true"
        >
          <path
            d="M1.5 5.8L4.7 9L11.2 2"
            stroke="currentColor"
            strokeWidth="1.6"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
          <path
            d="M5.6 5.8L8.8 9L15.1 2"
            stroke="currentColor"
            strokeWidth="1.6"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
      ) : (
        <svg
          width="12"
          height="11"
          viewBox="0 0 12 11"
          fill="none"
          aria-hidden="true"
        >
          <path
            d="M1.5 5.8L4.7 9L10.8 2"
            stroke="currentColor"
            strokeWidth="1.6"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
      )}
    </span>
  );
}
