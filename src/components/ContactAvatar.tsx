import { useEffect, useState } from 'react';
import { People20Regular } from '@fluentui/react-icons';

interface ContactAvatarProps {
  name: string;
  phone: string;
  avatarUrl?: string;
  isGroup?: boolean;
  isOnline?: boolean;
  size?: 'sm' | 'md' | 'lg';
}

const sizeClasses: Record<'sm' | 'md' | 'lg', string> = {
  sm: 'h-9 w-9 text-xs',
  md: 'h-10 w-10 text-sm',
  lg: 'h-20 w-20 text-2xl',
};

function avatarInitial(name: string, phone: string): string {
  const clean = name.trim();
  if (clean.length > 0) return clean.charAt(0);
  return phone.slice(-2) || '؟';
}

export function ContactAvatar({
  name,
  phone,
  avatarUrl,
  isGroup = false,
  isOnline = false,
  size = 'md',
}: ContactAvatarProps) {
  const [imgFailed, setImgFailed] = useState(false);

  useEffect(() => {
    setImgFailed(false);
  }, [avatarUrl]);

  const showImage = Boolean(avatarUrl && avatarUrl.trim()) && !imgFailed;

  return (
    <div className="relative inline-flex shrink-0">
      <div
        className={`flex items-center justify-center overflow-hidden rounded-full bg-[var(--accent-info-bg)] font-semibold text-[var(--accent-info)] ${sizeClasses[size]}`}
      >
        {showImage ? (
          <img
            src={avatarUrl}
            alt={name || phone}
            loading="lazy"
            onError={() => setImgFailed(true)}
            className="h-full w-full object-cover"
          />
        ) : isGroup ? (
          <People20Regular />
        ) : (
          avatarInitial(name, phone)
        )}
      </div>

      {isOnline && !isGroup && (
        <span
          title="متصل الآن"
          className="absolute bottom-0 start-0 h-2.5 w-2.5 rounded-full border-2 border-[var(--bg-surface)] bg-emerald-400"
        />
      )}
    </div>
  );
}
