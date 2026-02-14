import { create } from "zustand";
import { tauriInvoke } from "@/hooks/useTauriCommand";
import type { SyncMode, ViewMode } from "@/types";

interface SettingsStore {
  language: string;
  syncMode: SyncMode;
  syncIntervalSeconds: number;
  viewMode: ViewMode;
  thumbnailCacheMaxMb: number;
  isLoaded: boolean;

  loadSettings: () => Promise<void>;
  setSetting: (key: string, value: string) => Promise<void>;
  setLanguage: (lang: string) => void;
}

const SETTING_KEYS = [
  "sync_mode",
  "sync_interval_seconds",
  "view_mode",
  "language",
  "thumbnail_cache_max_mb",
] as const;

export const useSettingsStore = create<SettingsStore>((set) => ({
  language: "zh-CN",
  syncMode: "auto",
  syncIntervalSeconds: 300,
  viewMode: "lg",
  thumbnailCacheMaxMb: 500,
  isLoaded: false,

  loadSettings: async () => {
    const entries = await Promise.all(
      SETTING_KEYS.map(async (key) => {
        const value = await tauriInvoke<string>("get_setting", { key });
        return [key, value] as const;
      }),
    );

    const updates: Partial<{
      language: string;
      syncMode: SyncMode;
      syncIntervalSeconds: number;
      viewMode: ViewMode;
      thumbnailCacheMaxMb: number;
    }> = {};

    for (const [key, value] of entries) {
      if (value === null) continue;
      switch (key) {
        case "language":
          updates.language = value;
          break;
        case "sync_mode":
          if (value === "auto" || value === "manual") {
            updates.syncMode = value as SyncMode;
          }
          break;
        case "sync_interval_seconds":
          updates.syncIntervalSeconds = Number(value);
          break;
        case "view_mode":
          if (
            value === "xl" ||
            value === "lg" ||
            value === "md" ||
            value === "sm"
          ) {
            updates.viewMode = value as ViewMode;
          }
          break;
        case "thumbnail_cache_max_mb":
          updates.thumbnailCacheMaxMb = Number(value);
          break;
      }
    }

    set({ ...updates, isLoaded: true });
  },

  setSetting: async (key: string, value: string) => {
    const result = await tauriInvoke("set_setting", { key, value });
    if (result !== null) {
      // Reflect known keys in local state immediately.
      switch (key) {
        case "language":
          set({ language: value });
          break;
        case "sync_mode":
          if (value === "auto" || value === "manual") {
            set({ syncMode: value as SyncMode });
          }
          break;
        case "sync_interval_seconds":
          set({ syncIntervalSeconds: Number(value) });
          break;
        case "view_mode":
          if (
            value === "xl" ||
            value === "lg" ||
            value === "md" ||
            value === "sm"
          ) {
            set({ viewMode: value as ViewMode });
          }
          break;
        case "thumbnail_cache_max_mb":
          set({ thumbnailCacheMaxMb: Number(value) });
          break;
      }
    }
  },

  setLanguage: (lang: string) => {
    set({ language: lang });
  },
}));
