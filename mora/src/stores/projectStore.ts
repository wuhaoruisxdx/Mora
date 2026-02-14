import { create } from "zustand";
import type { ProjectItem } from "@/types";
import { tauriInvoke } from "@/hooks/useTauriCommand";
import { useFolderStore } from "@/stores/folderStore";

interface ProjectStore {
  projects: ProjectItem[];
  currentProjectId: string | null;
  loadProjects: () => Promise<void>;
  createProject: (name: string, rootPath: string) => Promise<void>;
  deleteProject: (projectId: string) => Promise<void>;
  selectProject: (projectId: string) => Promise<void>;
  refreshProject: (projectId: string) => Promise<void>;
  clearSelection: () => void;
}

export const useProjectStore = create<ProjectStore>((set, get) => ({
  projects: [],
  currentProjectId: null,

  loadProjects: async () => {
    const projects = await tauriInvoke<ProjectItem[]>("get_projects");
    if (projects) {
      set({ projects });
    }
  },

  createProject: async (name: string, rootPath: string) => {
    const result = await tauriInvoke<ProjectItem>("create_project", {
      name,
      rootPath,
    });
    if (result) {
      await get().loadProjects();
      // Automatically select the new project
      await get().selectProject(result.id);
    }
  },

  deleteProject: async (projectId: string) => {
    await tauriInvoke("delete_project", { projectId });
    const { currentProjectId } = get();
    if (currentProjectId === projectId) {
      set({ currentProjectId: null });
      // Clear the folder tree since the project is gone
      useFolderStore.getState().loadFolderTree();
    }
    await get().loadProjects();
  },

  selectProject: async (projectId: string) => {
    set({ currentProjectId: projectId });
    // Reload the folder tree for this project
    await useFolderStore.getState().loadFolderTree(projectId);
  },

  refreshProject: async (projectId: string) => {
    await tauriInvoke<ProjectItem>("refresh_project", { projectId });
    await get().loadProjects();
    // Reload folder tree if this is the current project
    const { currentProjectId } = get();
    if (currentProjectId === projectId) {
      await useFolderStore.getState().loadFolderTree(projectId);
    }
  },

  clearSelection: () => {
    set({ currentProjectId: null });
  },
}));
