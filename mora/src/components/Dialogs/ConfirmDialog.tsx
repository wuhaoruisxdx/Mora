import { AlertTriangle, X } from "lucide-react";
import { useTranslation } from "react-i18next";

interface ConfirmDialogProps {
  open: boolean;
  title?: string;
  message?: string;
  onConfirm: () => void;
  onCancel: () => void;
  confirmLabel?: string;
  danger?: boolean;
}

export function ConfirmDialog({
  open,
  title,
  message,
  onConfirm,
  onCancel,
  confirmLabel,
  danger = false,
}: ConfirmDialogProps) {
  const { t } = useTranslation();

  const resolvedTitle = title ?? t('dialog.confirm');
  const resolvedMessage = message ?? t('dialog.confirm');
  const resolvedConfirmLabel = confirmLabel ?? t('dialog.confirm');

  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center">
      {/* Backdrop */}
      <div
        className="absolute inset-0 bg-black/40"
        onClick={onCancel}
      />

      {/* Dialog card */}
      <div className="relative bg-white border-2 border-black shadow-[6px_6px_0_#ffd700] w-full max-w-md mx-4 select-none">
        {/* Header */}
        <div className="flex items-center justify-between px-5 py-4 border-b-2 border-black">
          <div className="flex items-center gap-2">
            {danger && <AlertTriangle size={20} className="text-[#ff6b6b]" />}
            <h2 className="text-lg font-bold text-black">{resolvedTitle}</h2>
          </div>
          <button
            onClick={onCancel}
            className="p-1 hover:bg-gray-100 border-2 border-transparent hover:border-black transition-colors"
          >
            <X size={18} />
          </button>
        </div>

        {/* Body */}
        <div className="px-5 py-6">
          <p className="text-sm font-semibold text-gray-700">{resolvedMessage}</p>
        </div>

        {/* Footer */}
        <div className="flex items-center justify-end gap-3 px-5 py-4 border-t-2 border-black bg-gray-50">
          <button
            onClick={onCancel}
            className="px-5 py-2 text-sm font-bold border-2 border-black bg-white
              shadow-[4px_4px_0_black] hover:shadow-[2px_2px_0_black]
              hover:translate-x-[2px] hover:translate-y-[2px]
              active:shadow-none active:translate-x-[4px] active:translate-y-[4px]
              transition-all"
          >
            {t('dialog.cancel')}
          </button>
          <button
            onClick={onConfirm}
            className={`px-5 py-2 text-sm font-bold border-2 border-black text-white
              shadow-[4px_4px_0_black] hover:shadow-[2px_2px_0_black]
              hover:translate-x-[2px] hover:translate-y-[2px]
              active:shadow-none active:translate-x-[4px] active:translate-y-[4px]
              transition-all rounded-full
              ${danger ? "bg-red-500 hover:bg-red-600" : "bg-[#ff6b6b] hover:bg-[#ff5252]"}`}
          >
            {resolvedConfirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
