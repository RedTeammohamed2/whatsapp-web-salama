import { useEffect } from 'react';
import { useQuery } from '@tanstack/react-query';
import { IconRail } from './components/IconRail';
import { ChatsPage } from './features/chats/ChatsPage';
import { PromptsPage } from './features/prompts/PromptsPage';
import { SettingsPage } from './features/settings/SettingsPage';
import { LogsPage } from './features/logs/LogsPage';
import { useRealtimeEvents } from './hooks/useRealtimeEvents';
import { useUiStore } from './store/uiStore';
import { tauriApi } from './services/tauriApi';

export default function App() {
  useRealtimeEvents();
  const { activeNav, theme, setActiveNav, setTheme, toggleTheme } = useUiStore();

  const settingsQuery = useQuery({
    queryKey: ['settings'],
    queryFn: tauriApi.getSettings,
  });
  const waStatusQuery = useQuery({
    queryKey: ['wa-status'],
    queryFn: tauriApi.waGetStatus,
    refetchInterval: 5_000,
  });
  const syncStatusQuery = useQuery({
    queryKey: ['wa-sync-status'],
    queryFn: tauriApi.waGetSyncStatus,
    refetchInterval: 5_000,
  });
  const keysQuery = useQuery({
    queryKey: ['api-keys'],
    queryFn: tauriApi.getAiApiKeyStatus,
  });
  const pendingApprovalsQuery = useQuery({
    queryKey: ['pending-count'],
    queryFn: () => tauriApi.listApprovals({ page: 1, pageSize: 1 }, 'PENDING'),
    refetchInterval: 15_000,
  });

  useEffect(() => {
    if (settingsQuery.data?.theme) {
      setTheme(settingsQuery.data.theme);
    }
  }, [settingsQuery.data?.theme, setTheme]);

  const handleToggleTheme = () => {
    const nextTheme = theme === 'dark' ? 'light' : 'dark';
    toggleTheme();
    if (settingsQuery.data) {
      void tauriApi.updateSettings({ ...settingsQuery.data, theme: nextTheme });
    }
  };

  const activeProvider = settingsQuery.data?.aiProvider ?? 'gemini';
  const activeKeyConfigured =
    keysQuery.data?.find((k) => k.provider === activeProvider)?.configured ?? true;

  return (
    <div className="flex h-full w-full overflow-hidden bg-[var(--bg-mica)] text-[var(--text-primary)]">
      <IconRail
        activeNav={activeNav}
        theme={theme}
        waConnected={waStatusQuery.data?.state === 'connected'}
        pendingCount={pendingApprovalsQuery.data?.totalItems ?? 0}
        onSelectNav={setActiveNav}
        onToggleTheme={handleToggleTheme}
      />

      {activeNav === 'chats' && (
        <ChatsPage
          confirmBeforeSend={settingsQuery.data?.confirmBeforeSend ?? true}
          waState={waStatusQuery.data?.state ?? 'disconnected'}
          syncStatus={syncStatusQuery.data}
          aiKeyMissing={!activeKeyConfigured}
          targetPhoneMissing={
            settingsQuery.isSuccess &&
            !(settingsQuery.data?.targetSummaryPhone ?? '').trim()
          }
          onOpenSettings={() => setActiveNav('settings')}
        />
      )}
      {activeNav === 'prompts' && <PromptsPage />}
      {activeNav === 'settings' && <SettingsPage />}
      {activeNav === 'logs' && <LogsPage />}
    </div>
  );
}
