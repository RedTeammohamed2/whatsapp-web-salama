import {
  ChatMultiple24Filled,
  ChatMultiple24Regular,
  History24Filled,
  History24Regular,
  Settings24Filled,
  Settings24Regular,
  Sparkle24Filled,
  Sparkle24Regular,
  WeatherMoon20Regular,
  WeatherSunny20Regular,
} from '@fluentui/react-icons';
import type { ActiveNav, ThemeMode } from '../types/api';

interface IconRailProps {
  activeNav: ActiveNav;
  theme: ThemeMode;
  waConnected: boolean;
  pendingCount?: number;
  onSelectNav: (nav: ActiveNav) => void;
  onToggleTheme: () => void;
}

const navItems: Array<{
  id: ActiveNav;
  label: string;
  IconRegular: typeof ChatMultiple24Regular;
  IconFilled: typeof ChatMultiple24Filled;
}> = [
  {
    id: 'chats',
    label: 'الشاتات والموافقات',
    IconRegular: ChatMultiple24Regular,
    IconFilled: ChatMultiple24Filled,
  },
  {
    id: 'prompts',
    label: 'قوالب System Prompt',
    IconRegular: Sparkle24Regular,
    IconFilled: Sparkle24Filled,
  },
  {
    id: 'logs',
    label: 'سجل العمليات',
    IconRegular: History24Regular,
    IconFilled: History24Filled,
  },
  {
    id: 'settings',
    label: 'ربط واتساب والإعدادات',
    IconRegular: Settings24Regular,
    IconFilled: Settings24Filled,
  },
];

export function IconRail({
  activeNav,
  theme,
  waConnected,
  pendingCount = 0,
  onSelectNav,
  onToggleTheme,
}: IconRailProps) {
  return (
    <aside
      aria-label="التنقل الرئيسي"
      className="flex h-full w-14 shrink-0 flex-col items-center justify-between border-e border-[var(--border-stroke)] bg-[var(--bg-rail)] py-3"
    >
      <div className="flex flex-col items-center gap-2">
        <div
          title={waConnected ? 'واتساب متصل' : 'واتساب غير متصل'}
          className="relative mb-2 flex h-9 w-9 items-center justify-center rounded-xl bg-[var(--accent-primary)] text-sm font-bold text-white"
        >
          س
          <span
            className={`absolute -bottom-0.5 -start-0.5 h-2.5 w-2.5 rounded-full border-2 border-[var(--bg-rail)] ${
              waConnected ? 'bg-emerald-400' : 'bg-amber-400'
            }`}
          />
        </div>

        {navItems.map(({ id, label, IconRegular, IconFilled }) => {
          const active = activeNav === id;
          const Icon = active ? IconFilled : IconRegular;
          return (
            <button
              key={id}
              type="button"
              title={label}
              aria-label={label}
              aria-current={active ? 'page' : undefined}
              onClick={() => onSelectNav(id)}
              className={`relative flex h-10 w-10 cursor-pointer items-center justify-center rounded-lg transition-colors ${
                active
                  ? 'bg-[var(--bg-hover)] text-[var(--accent-primary)]'
                  : 'text-[var(--text-secondary)] hover:bg-[var(--bg-subtle)] hover:text-[var(--text-primary)]'
              }`}
            >
              {active && (
                <span className="absolute end-0 h-5 w-1 rounded-s bg-[var(--accent-primary)]" />
              )}
              <Icon />
              {id === 'chats' && pendingCount > 0 && (
                <span className="tabular-nums absolute -start-0.5 -top-0.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-[var(--accent-primary)] px-1 text-[10px] font-bold text-white">
                  {pendingCount > 99 ? '99+' : pendingCount}
                </span>
              )}
            </button>
          );
        })}
      </div>

      <button
        type="button"
        onClick={onToggleTheme}
        title={theme === 'dark' ? 'الوضع الفاتح' : 'الوضع الداكن'}
        aria-label={theme === 'dark' ? 'تفعيل الوضع الفاتح' : 'تفعيل الوضع الداكن'}
        className="flex h-10 w-10 cursor-pointer items-center justify-center rounded-lg text-[var(--text-secondary)] transition-colors hover:bg-[var(--bg-subtle)] hover:text-[var(--text-primary)]"
      >
        {theme === 'dark' ? <WeatherSunny20Regular /> : <WeatherMoon20Regular />}
      </button>
    </aside>
  );
}
