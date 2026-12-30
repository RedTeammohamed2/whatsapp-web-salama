import { create } from 'zustand';
import type { ActiveNav, ThemeMode } from '../types/api';

export type TypingState = 'composing' | 'recording' | 'paused';

interface UiState {
  theme: ThemeMode;
  activeNav: ActiveNav;
  selectedContactId: number | null;
  typingByContact: Record<number, TypingState>;
  setTheme: (theme: ThemeMode) => void;
  toggleTheme: () => void;
  setActiveNav: (nav: ActiveNav) => void;
  setSelectedContactId: (id: number | null) => void;
  setContactTyping: (contactId: number, state: TypingState) => void;
}

export const useUiStore = create<UiState>((set) => ({
  theme: 'dark',
  activeNav: 'chats',
  selectedContactId: null,
  typingByContact: {},
  setTheme: (theme) => {
    document.documentElement.setAttribute('data-theme', theme);
    set({ theme });
  },
  toggleTheme: () =>
    set((state) => {
      const next: ThemeMode = state.theme === 'dark' ? 'light' : 'dark';
      document.documentElement.setAttribute('data-theme', next);
      return { theme: next };
    }),
  setActiveNav: (activeNav) => set({ activeNav }),
  setSelectedContactId: (selectedContactId) => set({ selectedContactId }),
  setContactTyping: (contactId, state) =>
    set((prev) => ({
      typingByContact: {
        ...prev.typingByContact,
        [contactId]: state,
      },
    })),
}));
