import { X, GitBranch, Monitor, Cloud, Copy } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ConflictItem, ConflictResolution } from "@/types";

interface ConflictDialogProps {
  open: boolean;
  conflict: ConflictItem | null;
  onResolve: (fileId: string, resolution: ConflictResolution) => void;
  onClose: () => void;
}

function formatDate(timestamp: number): string {
  return new Date(timestamp * 1000).toLocaleString();
}

export function ConflictDialog({
  open,
  conflict,
  onResolve,
  onClose,
}: ConflictDialogProps) {
  const { t } = useTranslation();

  if (!open || !conflict) return null;

  const handleResolve = (resolution: ConflictResolution) => {
    onResolve(conflict.file_id, resolution);
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center">
      {/* Backdrop */}
      <div className="absolute inset-0 bg-black/40" onClick={onClose} />

      {/* Dialog card */}
      <div className="relative bg-white border-2 border-black shadow-[6px_6px_0_#ffd700] w-full max-w-lg mx-4 select-none">
        {/* Header */}
        <div className="flex items-center justify-between px-5 py-4 border-b-2 border-black">
          <div className="flex items-center gap-2">
            <GitBranch size={20} className="text-[#ff6b6b]" />
            <h2 className="text-lg font-bold text-black">{t('sync.conflict')}</h2>
          </div>
          <button
            onClick={onClose}
            className="p-1 hover:bg-gray-100 border-2 border-transparent hover:border-black transition-colors"
          >
            <X size={18} />
          </button>
        </div>

        {/* Body */}
        <div className="px-5 py-5 space-y-4">
          {/* File name */}
          <div className="px-4 py-3 border-2 border-black bg-[#ffd700]/10 shadow-[3px_3px_0_#ffd700]">
            <p className="text-xs font-bold text-gray-500 uppercase tracking-wider">{t('file.name')}</p>
            <p className="text-sm font-bold text-black mt-0.5 break-all">
              {conflict.file_name}
            </p>
          </div>

          {/* Comparison */}
          <div className="grid grid-cols-2 gap-3">
            {/* Local version */}
            <div className="p-3 border-2 border-black bg-amber-50 shadow-[3px_3px_0_#ffd700]">
              <div className="flex items-center gap-1.5 mb-2">
                <Monitor size={14} className="text-amber-700" />
                <span className="text-xs font-bold text-amber-800 uppercase tracking-wider">
                  {t('sync.local')}
                </span>
              </div>
              <p className="text-[10px] font-semibold text-gray-500 uppercase">{t('file.modifiedAt')}</p>
              <p className="text-xs font-bold text-black">
                {formatDate(conflict.local_modified)}
              </p>
              <p className="text-[10px] font-semibold text-gray-500 uppercase mt-1.5">{t('sync.hash')}</p>
              <p className="text-[10px] font-mono text-gray-600 truncate">
                {conflict.local_hash}
              </p>
            </div>

            {/* Remote version */}
            <div className="p-3 border-2 border-black bg-blue-50 shadow-[3px_3px_0_#3b82f6]">
              <div className="flex items-center gap-1.5 mb-2">
                <Cloud size={14} className="text-blue-700" />
                <span className="text-xs font-bold text-blue-800 uppercase tracking-wider">
                  {t('sync.remote')}
                </span>
              </div>
              <p className="text-[10px] font-semibold text-gray-500 uppercase">{t('file.modifiedAt')}</p>
              <p className="text-xs font-bold text-black">
                {formatDate(conflict.remote_modified)}
              </p>
              <p className="text-[10px] font-semibold text-gray-500 uppercase mt-1.5">{t('sync.hash')}</p>
              <p className="text-[10px] font-mono text-gray-600 truncate">
                {conflict.remote_hash}
              </p>
            </div>
          </div>
        </div>

        {/* Footer: Resolution buttons */}
        <div className="flex items-center justify-center gap-3 px-5 py-4 border-t-2 border-black bg-gray-50">
          <button
            onClick={() => handleResolve("keep_local")}
            className="flex items-center gap-1.5 px-4 py-2 text-xs font-bold border-2 border-black
              bg-[#ffd700] text-black
              shadow-[4px_4px_0_black] hover:shadow-[2px_2px_0_black]
              hover:translate-x-[2px] hover:translate-y-[2px]
              active:shadow-none active:translate-x-[4px] active:translate-y-[4px]
              transition-all rounded-full"
          >
            <Monitor size={14} />
            {t('sync.keepLocal')}
          </button>
          <button
            onClick={() => handleResolve("keep_remote")}
            className="flex items-center gap-1.5 px-4 py-2 text-xs font-bold border-2 border-black
              bg-[#3b82f6] text-white
              shadow-[4px_4px_0_black] hover:shadow-[2px_2px_0_black]
              hover:translate-x-[2px] hover:translate-y-[2px]
              active:shadow-none active:translate-x-[4px] active:translate-y-[4px]
              transition-all rounded-full"
          >
            <Cloud size={14} />
            {t('sync.keepRemote')}
          </button>
          <button
            onClick={() => handleResolve("keep_both")}
            className="flex items-center gap-1.5 px-4 py-2 text-xs font-bold border-2 border-black
              bg-[#22c55e] text-white
              shadow-[4px_4px_0_black] hover:shadow-[2px_2px_0_black]
              hover:translate-x-[2px] hover:translate-y-[2px]
              active:shadow-none active:translate-x-[4px] active:translate-y-[4px]
              transition-all rounded-full"
          >
            <Copy size={14} />
            {t('sync.keepBoth')}
          </button>
        </div>
      </div>
    </div>
  );
}
