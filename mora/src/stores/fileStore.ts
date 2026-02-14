import { create } from "zustand";
import type { FileItem, ViewMode } from "@/types";
import { tauriInvoke } from "@/hooks/useTauriCommand";

interface FileStore {
  files: FileItem[];
  selectedFileIds: Set<string>;
  viewMode: ViewMode;
  isLoading: boolean;

  loadFiles: (folderId: string) => Promise<void>;
  selectFile: (fileId: string, multi: boolean) => void;
  selectRange: (fileId: string) => void;
  selectAll: () => void;
  clearSelection: () => void;
  renameFile: (fileId: string, newName: string) => Promise<void>;
  moveFiles: (fileIds: string[], targetFolderId: string) => Promise<void>;
  copyFiles: (fileIds: string[], targetFolderId: string) => Promise<void>;
  deleteFiles: (fileIds: string[]) => Promise<void>;
  setViewMode: (mode: ViewMode) => void;
}

/**
 * Track the last single-clicked file index for shift+click range selection.
 * Stored outside of Zustand state to avoid unnecessary re-renders.
 */
let lastClickedIndex: number | null = null;

/**
 * Read persisted view mode from localStorage, falling back to "lg".
 */
function getPersistedViewMode(): ViewMode {
  try {
    const stored = localStorage.getItem("mora-view-mode");
    if (stored === "xl" || stored === "lg" || stored === "md" || stored === "sm") {
      return stored;
    }
  } catch {
    // localStorage may not be available
  }
  return "lg";
}

export const useFileStore = create<FileStore>((set, get) => ({
  files: [],
  selectedFileIds: new Set<string>(),
  viewMode: getPersistedViewMode(),
  isLoading: false,

  loadFiles: async (folderId: string) => {
    set({ isLoading: true });
    const files = await tauriInvoke<FileItem[]>("list_files", {
      folderId,
    });
    set({
      files: files ?? [],
      selectedFileIds: new Set<string>(),
      isLoading: false,
    });
    lastClickedIndex = null;
  },

  /**
   * Single click or Ctrl/Cmd+click selection.
   * - `multi = false`: replace selection with clicked file.
   * - `multi = true` (Ctrl/Cmd held): toggle the clicked file in the set.
   */
  selectFile: (fileId: string, multi: boolean) => {
    const { files } = get();
    const clickedIndex = files.findIndex((f) => f.id === fileId);
    if (clickedIndex === -1) return;

    lastClickedIndex = clickedIndex;

    if (multi) {
      set((state) => {
        const next = new Set(state.selectedFileIds);
        if (next.has(fileId)) {
          next.delete(fileId);
        } else {
          next.add(fileId);
        }
        return { selectedFileIds: next };
      });
    } else {
      set({ selectedFileIds: new Set([fileId]) });
    }
  },

  /**
   * Shift+click range selection.
   * Selects all files between the last single-clicked file and the
   * shift-clicked file (inclusive), replacing the current selection.
   * If there is no prior anchor, behaves like a normal single select.
   */
  selectRange: (fileId: string) => {
    const { files } = get();
    const clickedIndex = files.findIndex((f) => f.id === fileId);
    if (clickedIndex === -1) return;

    if (lastClickedIndex === null) {
      // No prior anchor -- treat as single select.
      lastClickedIndex = clickedIndex;
      set({ selectedFileIds: new Set([fileId]) });
      return;
    }

    const start = Math.min(lastClickedIndex, clickedIndex);
    const end = Math.max(lastClickedIndex, clickedIndex);

    const rangeIds = new Set<string>();
    for (let i = start; i <= end; i++) {
      rangeIds.add(files[i].id);
    }
    set({ selectedFileIds: rangeIds });
  },

  selectAll: () => {
    const { files } = get();
    set({ selectedFileIds: new Set(files.map((f) => f.id)) });
  },

  clearSelection: () => {
    lastClickedIndex = null;
    set({ selectedFileIds: new Set<string>() });
  },

  renameFile: async (fileId: string, newName: string) => {
    const result = await tauriInvoke("rename_file", {
      fileId,
      newName,
    });
    if (result !== null) {
      set((state) => ({
        files: state.files.map((f) =>
          f.id === fileId ? { ...f, name: newName } : f,
        ),
      }));
    }
  },

  moveFiles: async (fileIds: string[], targetFolderId: string) => {
    const result = await tauriInvoke("move_files", {
      fileIds,
      targetFolderId,
    });
    if (result !== null) {
      // Remove moved files from current list.
      set((state) => ({
        files: state.files.filter((f) => !fileIds.includes(f.id)),
        selectedFileIds: new Set<string>(),
      }));
    }
  },

  copyFiles: async (fileIds: string[], targetFolderId: string) => {
    await tauriInvoke("copy_files", { fileIds, targetFolderId });
  },

  deleteFiles: async (fileIds: string[]) => {
    const result = await tauriInvoke("delete_files", { fileIds });
    if (result !== null) {
      set((state) => ({
        files: state.files.filter((f) => !fileIds.includes(f.id)),
        selectedFileIds: new Set<string>(),
      }));
    }
  },

  setViewMode: (mode: ViewMode) => {
    try {
      localStorage.setItem("mora-view-mode", mode);
    } catch {
      // localStorage may not be available
    }
    set({ viewMode: mode });
  },
}));
