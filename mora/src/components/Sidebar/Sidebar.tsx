import { useEffect, useState } from "react";
import { Settings } from "lucide-react";
import { Favorites } from "./Favorites";
import { RecentFolders } from "./RecentFolders";
import { FolderTree } from "./FolderTree";
import { ProjectList } from "./ProjectList";
import { useFolderStore } from "@/stores/folderStore";
import { useProjectStore } from "@/stores/projectStore";
import { StorageConfigDialog } from "@/components/Dialogs/StorageConfigDialog";

export function Sidebar() {
  const loadFolderTree = useFolderStore((s) => s.loadFolderTree);
  const loadFavorites = useFolderStore((s) => s.loadFavorites);
  const loadRecentFolders = useFolderStore((s) => s.loadRecentFolders);
  const loadProjects = useProjectStore((s) => s.loadProjects);

  const [storageDialogOpen, setStorageDialogOpen] = useState(false);

  useEffect(() => {
    loadProjects();
    loadFolderTree();
    loadFavorites();
    loadRecentFolders();
  }, [loadProjects, loadFolderTree, loadFavorites, loadRecentFolders]);

  return (
    <>
      <aside
        className="w-60 h-full flex flex-col bg-white border-r-2 border-black overflow-hidden select-none"
      >
        {/* Projects section */}
        <div className="pt-2">
          <ProjectList />
        </div>

        {/* Divider */}
        <div className="mx-3 border-t-2 border-black/10" />

        {/* Favorites section */}
        <div className="pt-2">
          <Favorites />
        </div>

        {/* Divider */}
        <div className="mx-3 border-t-2 border-black/10" />

        {/* Recent Folders section */}
        <div className="pt-1">
          <RecentFolders />
        </div>

        {/* Divider */}
        <div className="mx-3 border-t-2 border-black/10" />

        {/* Folder Tree section (takes remaining space) */}
        <div className="flex-1 overflow-y-auto pt-1">
          <FolderTree />
        </div>

        {/* Bottom settings bar */}
        <div className="border-t-2 border-black p-2 flex items-center justify-between">
          <span className="text-xs font-bold text-gray-500 uppercase tracking-wider">
            Mora
          </span>
          <button
            onClick={() => setStorageDialogOpen(true)}
            className="p-1.5 hover:bg-[#ffd700]/30 transition-colors border-2 border-transparent
              hover:border-black rounded-full"
            title="Storage Settings"
          >
            <Settings size={16} className="text-black" />
          </button>
        </div>
      </aside>

      <StorageConfigDialog
        open={storageDialogOpen}
        onClose={() => setStorageDialogOpen(false)}
      />
    </>
  );
}
