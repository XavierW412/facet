import { create } from 'zustand';

import type { Language } from './i18n';

/** 前端全局状态（T-22 展开）。 */
interface AppState {
  /** 当前界面语言。 */
  language: Language;
  /** 后端是否已连接。 */
  backendConnected: boolean;
  setLanguage: (language: Language) => void;
  setBackendConnected: (connected: boolean) => void;
}

export const useAppStore = create<AppState>((set) => ({
  language: 'zh-CN',
  backendConnected: true,
  setLanguage: (language) => set({ language }),
  setBackendConnected: (backendConnected) => set({ backendConnected }),
}));
