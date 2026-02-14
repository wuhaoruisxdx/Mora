import { create } from "zustand";
import type {
  SyncState,
  SyncMode,
  SyncProgress,
  ConflictItem,
  ConflictResolution,
} from "@/types";
import { tauriInvoke } from "@/hooks/useTauriCommand";

interface SyncStore {
  syncState: SyncState;
  syncMode: SyncMode;
  conflicts: ConflictItem[];

  loadSyncStatus: () => Promise<void>;
  setSyncState: (state: SyncState) => void;
  setSyncMode: (mode: SyncMode) => Promise<void>;
  triggerSync: () => Promise<void>;
  loadSyncProgress: () => Promise<void>;
  resolveConflict: (
    fileId: string,
    resolution: ConflictResolution,
  ) => Promise<void>;
  loadConflicts: () => Promise<void>;
}

export const useSyncStore = create<SyncStore>((set, get) => ({
  syncState: { status: "unconfigured" },
  syncMode: "manual",
  conflicts: [],

  loadSyncStatus: async () => {
    const state = await tauriInvoke<SyncState>("get_sync_status");
    if (state) {
      set({ syncState: state });
    }
  },

  setSyncState: (syncState: SyncState) => {
    set({ syncState });
  },

  setSyncMode: async (mode: SyncMode) => {
    const result = await tauriInvoke("set_sync_mode", { mode });
    if (result !== null) {
      set({ syncMode: mode });
    }
  },

  triggerSync: async () => {
    set({
      syncState: {
        status: "syncing",
        progress: {
          total_files: 0,
          completed_files: 0,
          total_bytes: 0,
          transferred_bytes: 0,
          current_file: null,
        },
      },
    });

    const result = await tauriInvoke("trigger_sync");

    if (result === null) {
      // Command failed -- reset to idle (error was already logged).
      set({ syncState: { status: "idle" } });
    }
    // On success the backend will push state updates via Tauri events;
    // the UI will call setSyncState accordingly.
  },

  loadSyncProgress: async () => {
    const progress = await tauriInvoke<SyncProgress>("get_sync_progress");
    if (progress) {
      const current = get().syncState;
      if (current.status === "syncing") {
        set({
          syncState: {
            status: "syncing",
            progress,
          },
        });
      }
    }
  },

  resolveConflict: async (
    fileId: string,
    resolution: ConflictResolution,
  ) => {
    const result = await tauriInvoke("resolve_conflict", {
      fileId,
      resolution,
    });
    if (result !== null) {
      set((state) => ({
        conflicts: state.conflicts.filter((c) => c.file_id !== fileId),
      }));
    }
  },

  loadConflicts: async () => {
    const conflicts =
      await tauriInvoke<ConflictItem[]>("get_conflicts");
    if (conflicts) {
      set({ conflicts });
    }
  },
}));
