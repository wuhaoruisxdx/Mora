import { Clock } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useFolderStore } from "@/stores/folderStore";

function timeAgo(ts: number): string {
  const diff = Date.now() - ts;
  const minutes = Math.floor(diff / 60_000);
  if (minutes < 1) return "just now";
  if (minutes < 60) return `${minutes}m ago`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.floor(hours / 24);
  return `${days}d ago`;
}

export function RecentFolders() {
  const { t } = useTranslation();
  const recentFolders = useFolderStore((s) => s.recentFolders);
  const selectFolder = useFolderStore((s) => s.selectFolder);
  const currentFolderId = useFolderStore((s) => s.currentFolderId);

  return (
    <div className="mb-4">
      {/* Section header */}
      <div className="flex items-center gap-2 px-3 py-2 mb-1">
        <Clock size={14} className="text-[#ff6b6b]" />
        <span className="text-xs font-bold uppercase tracking-wider text-black">
          {t('sidebar.recentFolders')}
        </span>
      </div>

      {/* Recent items */}
      {recentFolders.length === 0 ? (
        <p className="px-4 py-1 text-xs text-gray-400 font-semibold">
          {t('sidebar.noRecent')}
        </p>
      ) : (
        <ul className="space-y-0.5">
          {recentFolders.map((item) => (
            <li key={item.id}>
              <button
                onClick={() => selectFolder(item.folder_id)}
                className={`w-full flex items-center gap-2 px-4 py-1.5 text-sm font-semibold text-black
                  hover:bg-[#ffd700]/20 transition-colors text-left group
                  ${currentFolderId === item.folder_id ? "bg-[#ffd700]/30" : ""}`}
              >
                <Clock size={12} className="shrink-0 text-gray-400 group-hover:text-[#ff6b6b]" />
                <span className="truncate flex-1">{item.folder_name}</span>
                <span className="text-[10px] text-gray-400 shrink-0">
                  {timeAgo(item.accessed_at)}
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
