import { useEffect } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { tauriApi } from '../services/tauriApi';
import { showToast } from '../components/FluentAlert';
import type { ApprovalItemView } from '../types/api';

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
          await tauriApi.onEvent('message:received', () => {
            void queryClient.invalidateQueries({ queryKey: ['chats'] });
            void queryClient.invalidateQueries({ queryKey: ['messages'] });
          })
        );
        cleanups.push(
          await tauriApi.onEvent<ApprovalItemView>('approval:created', (item) => {
            void queryClient.invalidateQueries({ queryKey: ['chats'] });
            void queryClient.invalidateQueries({ queryKey: ['contact-approvals'] });
            void queryClient.invalidateQueries({ queryKey: ['logs'] });
            showToast('info', `مسودة جديدة من ${item.contactName} (${item.shortCode})`);
          })
        );
        cleanups.push(
          await tauriApi.onEvent('approval:updated', () => {
            void queryClient.invalidateQueries({ queryKey: ['chats'] });
            void queryClient.invalidateQueries({ queryKey: ['contact-approvals'] });
            void queryClient.invalidateQueries({ queryKey: ['messages'] });
            void queryClient.invalidateQueries({ queryKey: ['logs'] });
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
