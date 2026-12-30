import { useEffect } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { tauriApi } from '../services/tauriApi';
import { showToast } from '../components/FluentAlert';
import type { ApprovalItemView, SystemNotice } from '../types/api';

/**
 * Subscribes to Tauri backend events cleanly (React 19 StrictMode safe:
 * cancels in-flight async listeners on unmount and coalesces rapid sync events).
 */
export function useRealtimeEvents() {
  const queryClient = useQueryClient();

  useEffect(() => {
    let disposed = false;
    let syncDebounceTimer: ReturnType<typeof setTimeout> | null = null;
    const cleanups: Array<() => void> = [];

    const register = async <T,>(
      eventName: string,
      handler: (payload: T) => void
    ) => {
      const unlisten = await tauriApi.onEvent<T>(eventName, (payload) => {
        if (!disposed) {
          handler(payload);
        }
      });
      if (disposed) {
        unlisten();
      } else {
        cleanups.push(unlisten);
      }
    };

    const scheduleChatsRefresh = () => {
      if (syncDebounceTimer) clearTimeout(syncDebounceTimer);
      syncDebounceTimer = setTimeout(() => {
        if (disposed) return;
        void queryClient.invalidateQueries({ queryKey: ['chats'] });
        void queryClient.invalidateQueries({ queryKey: ['selected-contact'] });
        void queryClient.invalidateQueries({ queryKey: ['messages'] });
      }, 250);
    };

    const bind = async () => {
      try {
        await register('wa:status', () => {
          void queryClient.invalidateQueries({ queryKey: ['wa-status'] });
        });
        await register('wa:sync', () => {
          void queryClient.invalidateQueries({ queryKey: ['wa-sync-status'] });
        });
        await register('chats:synced', () => {
          scheduleChatsRefresh();
        });
        await register('message:received', () => {
          scheduleChatsRefresh();
        });
        await register<ApprovalItemView>('approval:created', (item) => {
          void queryClient.invalidateQueries({ queryKey: ['chats'] });
          void queryClient.invalidateQueries({ queryKey: ['selected-contact'] });
          void queryClient.invalidateQueries({ queryKey: ['contact-approvals'] });
          void queryClient.invalidateQueries({ queryKey: ['pending-count'] });
          void queryClient.invalidateQueries({ queryKey: ['logs'] });
          showToast('info', `مسودة جديدة من ${item.contactName} (${item.shortCode})`);
        });
        await register('approval:updated', () => {
          void queryClient.invalidateQueries({ queryKey: ['chats'] });
          void queryClient.invalidateQueries({ queryKey: ['selected-contact'] });
          void queryClient.invalidateQueries({ queryKey: ['contact-approvals'] });
          void queryClient.invalidateQueries({ queryKey: ['pending-count'] });
          void queryClient.invalidateQueries({ queryKey: ['messages'] });
          void queryClient.invalidateQueries({ queryKey: ['logs'] });
        });
        await register('logs:updated', () => {
          void queryClient.invalidateQueries({ queryKey: ['logs'] });
        });
        await register<SystemNotice>('system:notice', (notice) => {
          showToast(notice.level, notice.message);
        });
      } catch {
        // Safe when running unit tests outside Tauri WebView.
      }
    };

    void bind();

    return () => {
      disposed = true;
      if (syncDebounceTimer) {
        clearTimeout(syncDebounceTimer);
      }
      for (const unlisten of cleanups) {
        unlisten();
      }
    };
  }, [queryClient]);
}
