import { Star } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useFolderStore } from "@/stores/folderStore";

export function Favorites() {
  const { t } = useTranslation();
  const favorites = useFolderStore((s) => s.favorites);
  const selectFolder = useFolderStore((s) => s.selectFolder);
  const currentFolderId = useFolderStore((s) => s.currentFolderId);

  return (
    <div className="mb-4">
      {/* Section header */}
      <div className="flex items-center gap-2 px-3 py-2 mb-1">
        <Star size={14} className="text-[#ffd700] fill-[#ffd700]" />
        <span className="text-xs font-bold uppercase tracking-wider text-black">
          {t('sidebar.favorites')}
        </span>
      </div>

      {/* Favorite items */}
      {favorites.length === 0 ? (
        <p className="px-4 py-1 text-xs text-gray-400 font-semibold">
          {t('sidebar.noFavorites')}
        </p>
      ) : (
        <ul className="space-y-0.5">
          {favorites.map((fav) => (
            <li key={fav.id}>
              <button
                onClick={() => selectFolder(fav.folder_id)}
                className={`w-full flex items-center gap-2 px-4 py-1.5 text-sm font-semibold text-black
                  hover:bg-[#ffd700]/20 transition-colors text-left truncate
                  ${currentFolderId === fav.folder_id ? "bg-[#ffd700]/30" : ""}`}
              >
                <Star size={12} className="shrink-0 text-[#ffd700] fill-[#ffd700]" />
                <span className="truncate">{fav.folder_name}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
