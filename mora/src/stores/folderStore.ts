import { create } from "zustand";
import type { FolderNode, FavoriteItem, RecentFolderItem } from "@/types";
import { tauriInvoke } from "@/hooks/useTauriCommand";

interface FolderStore {
  folderTree: FolderNode[];
  currentFolderId: string | null;
  favorites: FavoriteItem[];
  recentFolders: RecentFolderItem[];
  expandedFolderIds: Set<string>;

  loadFolderTree: (projectId?: string) => Promise<void>;
  selectFolder: (folderId: string) => Promise<void>;
  createFolder: (parentId: string | null, name: string) => Promise<void>;
  renameFolder: (folderId: string, newName: string) => Promise<void>;
  moveFolder: (folderId: string, newParentId: string) => Promise<void>;
  copyFolder: (folderId: string, targetId: string) => Promise<void>;
  deleteFolder: (folderId: string) => Promise<void>;
  toggleExpand: (folderId: string) => void;
  addFavorite: (folderId: string) => Promise<void>;
  removeFavorite: (folderId: string) => Promise<void>;
  loadFavorites: () => Promise<void>;
  loadRecentFolders: () => Promise<void>;
  findFolderById: (id: string) => FolderNode | null;
  getAncestorPath: (folderId: string) => FolderNode[];
  isFavorite: (folderId: string) => boolean;
}

/**
 * Recursively search for a folder node by id within a tree.
 */
function findInTree(tree: FolderNode[], id: string): FolderNode | null {
  for (const node of tree) {
    if (node.id === id) return node;
    const found = findInTree(node.children, id);
    if (found) return found;
  }
  return null;
}

/**
 * Walk up the tree from a given folder id to build the ancestor path
 * (root-first order). Uses parent_id references in the flat traversal.
 */
function buildAncestorPath(tree: FolderNode[], targetId: string): FolderNode[] {
  const path: FolderNode[] = [];
  let currentId: string | null = targetId;

  while (currentId) {
    const node = findInTree(tree, currentId);
    if (!node) break;
    path.unshift(node);
    currentId = node.parent_id;
  }

  return path;
}

export const useFolderStore = create<FolderStore>((set, get) => ({
  folderTree: [],
  currentFolderId: null,
  favorites: [],
  recentFolders: [],
  expandedFolderIds: new Set<string>(),

  loadFolderTree: async (projectId?: string) => {
    let tree: FolderNode[] | null;
    if (projectId) {
      tree = await tauriInvoke<FolderNode[]>("get_project_folder_tree", {
        projectId,
      });
    } else {
      tree = await tauriInvoke<FolderNode[]>("get_folder_tree");
    }
    if (tree) {
      set({ folderTree: tree });
    }
  },

  selectFolder: async (folderId: string) => {
    set({ currentFolderId: folderId });

    // Expand all ancestor folders so the selected folder is visible
    const { folderTree } = get();
    const ancestorPath = buildAncestorPath(folderTree, folderId);
    if (ancestorPath.length > 0) {
      set((state) => {
        const next = new Set(state.expandedFolderIds);
        for (const ancestor of ancestorPath) {
          next.add(ancestor.id);
        }
        return { expandedFolderIds: next };
      });
    }

    // Record access for recent folders tracking
    await tauriInvoke("record_folder_access", { folderId });

    // Reload recent folders list since we just accessed a folder
    await get().loadRecentFolders();
  },

  createFolder: async (parentId: string | null, name: string) => {
    const result = await tauriInvoke<FolderNode>("create_folder", {
      parentId,
      name,
    });
    if (result) {
      await get().loadFolderTree();
      // If created under a parent, expand it so the new folder is visible
      if (parentId) {
        set((state) => {
          const next = new Set(state.expandedFolderIds);
          next.add(parentId);
          return { expandedFolderIds: next };
        });
      }
    }
  },

  renameFolder: async (folderId: string, newName: string) => {
    const result = await tauriInvoke<FolderNode>("rename_folder", {
      folderId,
      newName,
    });
    if (result) {
      await get().loadFolderTree();
      await get().loadFavorites();
    }
  },

  moveFolder: async (folderId: string, newParentId: string) => {
    const result = await tauriInvoke<FolderNode>("move_folder", {
      folderId,
      newParentId,
    });
    if (result) {
      await get().loadFolderTree();
    }
  },

  copyFolder: async (folderId: string, targetId: string) => {
    const result = await tauriInvoke<FolderNode>("copy_folder", {
      folderId,
      targetId,
    });
    if (result) {
      await get().loadFolderTree();
    }
  },

  deleteFolder: async (folderId: string) => {
    await tauriInvoke("delete_folder", { folderId });
    const { currentFolderId } = get();
    if (currentFolderId === folderId) {
      set({ currentFolderId: null });
    }
    await get().loadFolderTree();
    await get().loadFavorites();
  },

  toggleExpand: (folderId: string) => {
    set((state) => {
      const next = new Set(state.expandedFolderIds);
      if (next.has(folderId)) {
        next.delete(folderId);
      } else {
        next.add(folderId);
      }
      return { expandedFolderIds: next };
    });
  },

  addFavorite: async (folderId: string) => {
    const result = await tauriInvoke<FavoriteItem>("add_favorite", {
      folderId,
    });
    if (result) {
      await get().loadFavorites();
    }
  },

  removeFavorite: async (folderId: string) => {
    await tauriInvoke("remove_favorite", { folderId });
    await get().loadFavorites();
  },

  loadFavorites: async () => {
    const favorites = await tauriInvoke<FavoriteItem[]>("get_favorites");
    if (favorites) {
      set({ favorites });
    }
  },

  loadRecentFolders: async () => {
    const recent =
      await tauriInvoke<RecentFolderItem[]>("get_recent_folders");
    if (recent) {
      set({ recentFolders: recent });
    }
  },

  findFolderById: (id: string) => {
    return findInTree(get().folderTree, id);
  },

  getAncestorPath: (folderId: string) => {
    return buildAncestorPath(get().folderTree, folderId);
  },

  isFavorite: (folderId: string) => {
    return get().favorites.some((f) => f.folder_id === folderId);
  },
}));
