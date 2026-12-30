import { create } from 'zustand';
import type { ActiveNav, ThemeMode } from '../types/api';

interface UiState {
  theme: ThemeMode;
  activeNav: ActiveNav;
  selectedContactId: number | null;
  setTheme: (theme: ThemeMode) => void;
  toggleTheme: () => void;
  setActiveNav: (nav: ActiveNav) => void;
  setSelectedContactId: (id: number | null) => void;
}

export const useUiStore = create<UiState>((set) => ({
  theme: 'dark',
  activeNav: 'chats',
  selectedContactId: null,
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
}));
