import { HardDrive, CheckCircle, RefreshCw, AlertTriangle, AlertCircle, CloudOff } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useFileStore } from "@/stores/fileStore";
import { useSyncStore } from "@/stores/syncStore";

export function StatusBar() {
  const { t } = useTranslation();
  const files = useFileStore((s) => s.files);
  const selectedIds = useFileStore((s) => s.selectedFileIds);
  const syncState = useSyncStore((s) => s.syncState);
  const conflicts = useSyncStore((s) => s.conflicts);

  const fileCount = files.length;
  const selectedCount = selectedIds.size;
  const syncedCount = files.filter((f) => f.sync_status === "synced").length;

  const renderSyncStatus = () => {
    switch (syncState.status) {
      case "unconfigured":
        return (
          <div className="flex items-center gap-1.5 text-gray-400">
            <CloudOff size={12} />
            <span>{t("sync.unconfigured")}</span>
          </div>
        );
      case "idle":
        return (
          <div className="flex items-center gap-1.5 text-green-600">
            <CheckCircle size={12} />
            <span>
              {t('statusBar.synced', { synced: syncedCount, total: fileCount })}
            </span>
          </div>
        );
      case "syncing": {
        const { progress } = syncState;
        const pct =
          progress.total_files > 0
            ? Math.round((progress.completed_files / progress.total_files) * 100)
            : 0;
        return (
          <div className="flex items-center gap-1.5 text-blue-600">
            <RefreshCw size={12} className="animate-spin" />
            <span>
              {t('sync.syncing')} {progress.completed_files}/{progress.total_files} ({pct}%)
              {progress.current_file && (
                <span className="ml-1 text-gray-400 truncate max-w-[120px] inline-block align-bottom">
                  {progress.current_file}
                </span>
              )}
            </span>
          </div>
        );
      }
      case "error":
        return (
          <div className="flex items-center gap-1.5 text-red-600">
            <AlertTriangle size={12} />
            <span className="truncate max-w-[200px]">
              {t('sync.error')}: {syncState.message}
            </span>
          </div>
        );
      default:
        return null;
    }
  };

  return (
    <footer className="flex items-center justify-between px-4 py-1 bg-white border-t-2 border-black text-xs font-semibold text-gray-600 select-none">
      {/* Left: File count */}
      <div className="flex items-center gap-1.5">
        <HardDrive size={12} />
        <span>
          {fileCount === 1 ? t('statusBar.item') : t('statusBar.items', { count: fileCount })}
          {selectedCount > 0 && ` \u00B7 ${t('statusBar.selected', { count: selectedCount })}`}
        </span>
      </div>

      {/* Center: Sync status */}
      {renderSyncStatus()}

      {/* Right: Conflicts + Storage info */}
      <div className="flex items-center gap-3">
        {conflicts.length > 0 && (
          <div className="flex items-center gap-1 text-amber-600">
            <AlertCircle size={12} />
            <span className="font-bold uppercase">
              {t('statusBar.conflicts', { count: conflicts.length })}
            </span>
          </div>
        )}
        {syncState.status !== "unconfigured" && (
          <div className="flex items-center gap-1.5 text-gray-400">
            <span>
              {t('statusBar.synced', { synced: syncedCount, total: fileCount })}
            </span>
          </div>
        )}
      </div>
    </footer>
  );
}
