import { useEffect } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { tauriApi } from '../services/tauriApi';
import { showToast } from '../components/FluentAlert';
import type { ApprovalItemView, SystemNotice } from '../types/api';

/** Subscribes to Tauri backend events and keeps TanStack Query caches fresh in real time. */
export function useRealtimeEvents() {
  const queryClient = useQueryClient();

  useEffect(() => {
    const cleanups: Array<() => void> = [];

    const bind = async () => {
      try {
        cleanups.push(
          await tauriApi.onEvent('wa:status', () => {
            void queryClient.invalidateQueries({ queryKey: ['wa-status'] });
          })
        );
        cleanups.push(
          await tauriApi.onEvent('wa:sync', () => {
            void queryClient.invalidateQueries({ queryKey: ['wa-sync-status'] });
          })
        );
        cleanups.push(
          await tauriApi.onEvent('chats:synced', () => {
            void queryClient.invalidateQueries({ queryKey: ['chats'] });
            void queryClient.invalidateQueries({ queryKey: ['selected-contact'] });
            void queryClient.invalidateQueries({ queryKey: ['messages'] });
          })
        );
        cleanups.push(
          await tauriApi.onEvent('message:received', () => {
            void queryClient.invalidateQueries({ queryKey: ['chats'] });
            void queryClient.invalidateQueries({ queryKey: ['selected-contact'] });
            void queryClient.invalidateQueries({ queryKey: ['messages'] });
          })
        );
        cleanups.push(
          await tauriApi.onEvent<ApprovalItemView>('approval:created', (item) => {
            void queryClient.invalidateQueries({ queryKey: ['chats'] });
            void queryClient.invalidateQueries({ queryKey: ['selected-contact'] });
            void queryClient.invalidateQueries({ queryKey: ['contact-approvals'] });
            void queryClient.invalidateQueries({ queryKey: ['pending-count'] });
            void queryClient.invalidateQueries({ queryKey: ['logs'] });
            showToast('info', `مسودة جديدة من ${item.contactName} (${item.shortCode})`);
          })
        );
        cleanups.push(
          await tauriApi.onEvent('approval:updated', () => {
            void queryClient.invalidateQueries({ queryKey: ['chats'] });
            void queryClient.invalidateQueries({ queryKey: ['selected-contact'] });
            void queryClient.invalidateQueries({ queryKey: ['contact-approvals'] });
            void queryClient.invalidateQueries({ queryKey: ['pending-count'] });
            void queryClient.invalidateQueries({ queryKey: ['messages'] });
            void queryClient.invalidateQueries({ queryKey: ['logs'] });
          })
        );
        cleanups.push(
          await tauriApi.onEvent('logs:updated', () => {
            void queryClient.invalidateQueries({ queryKey: ['logs'] });
          })
        );
        cleanups.push(
          await tauriApi.onEvent<SystemNotice>('system:notice', (notice) => {
            showToast(notice.level, notice.message);
          })
        );
      } catch {
        // Safe when running unit tests outside Tauri WebView.
      }
    };

    void bind();
    return () => {
      for (const unlisten of cleanups) {
        unlisten();
      }
    };
  }, [queryClient]);
}
