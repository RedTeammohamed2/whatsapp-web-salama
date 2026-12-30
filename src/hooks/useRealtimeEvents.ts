import { useEffect } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { tauriApi } from '../services/tauriApi';
import { showToast } from '../components/FluentAlert';
import { useUiStore } from '../store/uiStore';
import type {
  ApprovalItemView,
  ChatTypingEvent,
  ContactPresenceEvent,
  SystemNotice,
} from '../types/api';

/**
 * Subscribes to Tauri backend events cleanly (React 19 StrictMode safe:
 * cancels in-flight async listeners on unmount and coalesces rapid sync events).
 */
export function useRealtimeEvents() {
  const queryClient = useQueryClient();
  const setContactTyping = useUiStore((s) => s.setContactTyping);

  useEffect(() => {
    let disposed = false;
    let syncDebounceTimer: ReturnType<typeof setTimeout> | null = null;
    const typingTimers = new Map<number, ReturnType<typeof setTimeout>>();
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
        await register('receipt:updated', () => {
          void queryClient.invalidateQueries({ queryKey: ['messages'] });
          void queryClient.invalidateQueries({ queryKey: ['chats'] });
        });
        await register('contact:profile_updated', () => {
          void queryClient.invalidateQueries({ queryKey: ['chats'] });
          void queryClient.invalidateQueries({ queryKey: ['selected-contact'] });
        });
        await register<ContactPresenceEvent>('contact:presence', () => {
          void queryClient.invalidateQueries({ queryKey: ['chats'] });
          void queryClient.invalidateQueries({ queryKey: ['selected-contact'] });
        });
        await register<ChatTypingEvent>('contact:typing', (evt) => {
          setContactTyping(evt.contactId, evt.state);
          const prev = typingTimers.get(evt.contactId);
          if (prev) clearTimeout(prev);
          if (evt.state !== 'paused') {
            typingTimers.set(
              evt.contactId,
              setTimeout(() => {
                if (!disposed) {
                  setContactTyping(evt.contactId, 'paused');
                }
                typingTimers.delete(evt.contactId);
              }, 8000)
            );
          }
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
      for (const timer of typingTimers.values()) {
        clearTimeout(timer);
      }
      typingTimers.clear();
      for (const unlisten of cleanups) {
        unlisten();
      }
    };
  }, [queryClient, setContactTyping]);
}
