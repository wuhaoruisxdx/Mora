import { useState } from "react";
import { RefreshCw, CheckCircle, AlertTriangle, AlertCircle, CloudOff } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useSyncStore } from "@/stores/syncStore";
import { StorageConfigDialog } from "@/components/Dialogs/StorageConfigDialog";

export function SyncButton() {
  const { t } = useTranslation();
  const syncState = useSyncStore((s) => s.syncState);
  const triggerSync = useSyncStore((s) => s.triggerSync);
  const conflicts = useSyncStore((s) => s.conflicts);

  const [storageDialogOpen, setStorageDialogOpen] = useState(false);

  const isUnconfigured = syncState.status === "unconfigured";
  const isIdle = syncState.status === "idle";
  const isSyncing = syncState.status === "syncing";
  const isError = syncState.status === "error";

  const handleClick = () => {
    if (isUnconfigured) {
      setStorageDialogOpen(true);
      return;
    }
    if (!isSyncing) {
      triggerSync();
    }
  };

  // Build tooltip
  const tooltipText = isUnconfigured
    ? t("sync.unconfigured")
    : isIdle
      ? t("sync.idle")
      : isSyncing
        ? `${t("sync.syncing")}${syncState.status === "syncing" && syncState.progress.current_file ? `: ${syncState.progress.current_file}` : ""}`
        : `${t("sync.error")}: ${syncState.status === "error" ? syncState.message : ""}`;

  // Build syncing label with progress
  const syncingLabel =
    isSyncing && syncState.status === "syncing"
      ? `${t("sync.syncing")} ${syncState.progress.completed_files}/${syncState.progress.total_files}`
      : t("sync.syncing");

  const borderColor = isUnconfigured
    ? "border-gray-300"
    : isIdle
      ? "border-green-500"
      : isSyncing
        ? "border-blue-500"
        : "border-red-500";

  const bgColor = isUnconfigured
    ? "bg-gray-50 hover:bg-gray-100"
    : isIdle
      ? "bg-white hover:bg-green-50"
      : isSyncing
        ? "bg-blue-50"
        : "bg-red-50 hover:bg-red-100";

  const shadowColor = isUnconfigured
    ? "shadow-[3px_3px_0_#d1d5db]"
    : isIdle
      ? "shadow-[3px_3px_0_#22c55e]"
      : isSyncing
        ? "shadow-[3px_3px_0_#3b82f6]"
        : "shadow-[3px_3px_0_#ef4444]";

  const hoverShadow = isUnconfigured
    ? "hover:shadow-[1px_1px_0_#d1d5db]"
    : isIdle
      ? "hover:shadow-[1px_1px_0_#22c55e]"
      : isSyncing
        ? ""
        : "hover:shadow-[1px_1px_0_#ef4444]";

  return (
    <>
      <button
        onClick={handleClick}
        disabled={isSyncing}
        title={tooltipText}
        className={`relative flex items-center gap-1.5 px-3 py-1.5 text-sm font-bold border-2 ${borderColor} ${bgColor} ${shadowColor}
          ${hoverShadow}
          ${!isSyncing ? "hover:translate-x-[2px] hover:translate-y-[2px]" : ""}
          active:shadow-none active:translate-x-[3px] active:translate-y-[3px]
          transition-all rounded-full disabled:cursor-not-allowed`}
      >
        {isUnconfigured && (
          <>
            <CloudOff size={14} className="text-gray-400" />
            <span className="text-gray-500">{t("sync.unconfigured")}</span>
          </>
        )}
        {isIdle && (
          <>
            <CheckCircle size={14} className="text-green-600" />
            <span className="text-green-700">{t("sync.idle")}</span>
          </>
        )}
        {isSyncing && (
          <>
            <RefreshCw size={14} className="text-blue-600 animate-spin" />
            <span className="text-blue-700">{syncingLabel}</span>
          </>
        )}
        {isError && (
          <>
            <AlertTriangle size={14} className="text-red-600" />
            <span className="text-red-700">{t("sync.error")}</span>
          </>
        )}
        {/* Conflict badge overlay */}
        {conflicts.length > 0 && (
          <span
            className="absolute -top-1.5 -right-1.5 flex items-center justify-center w-4 h-4 text-[10px] font-bold text-white bg-orange-500 border border-white rounded-full"
            title={`${conflicts.length} conflict${conflicts.length > 1 ? "s" : ""}`}
          >
            <AlertCircle size={10} />
          </span>
        )}
      </button>

      <StorageConfigDialog
        open={storageDialogOpen}
        onClose={() => setStorageDialogOpen(false)}
      />
    </>
  );
}
