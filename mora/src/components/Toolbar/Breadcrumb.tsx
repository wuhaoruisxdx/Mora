import { ChevronRight, Home } from "lucide-react";
import { useFolderStore } from "@/stores/folderStore";

export function Breadcrumb() {
  const currentFolderId = useFolderStore((s) => s.currentFolderId);
  const getAncestorPath = useFolderStore((s) => s.getAncestorPath);
  const selectFolder = useFolderStore((s) => s.selectFolder);

  const pathSegments = currentFolderId ? getAncestorPath(currentFolderId) : [];

  const handleHomeClick = () => {
    // Deselect current folder (go to root)
    useFolderStore.setState({ currentFolderId: null });
  };

  return (
    <nav className="flex items-center gap-1 text-sm font-bold text-black select-none">
      <button
        onClick={handleHomeClick}
        className="hover:text-[#ff6b6b] transition-colors p-0.5"
      >
        <Home size={14} />
      </button>

      {pathSegments.map((segment, index) => (
        <span key={segment.id} className="flex items-center gap-1">
          <ChevronRight size={14} className="text-gray-400" />
          <button
            onClick={() => selectFolder(segment.id)}
            className={`hover:text-[#ff6b6b] transition-colors px-1 py-0.5
              ${index === pathSegments.length - 1 ? "bg-[#ffd700]/30 border-b-2 border-[#ffd700]" : ""}`}
          >
            {segment.name}
          </button>
        </span>
      ))}
    </nav>
  );
}
