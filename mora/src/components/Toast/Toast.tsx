import { create } from "zustand";
import { CheckCircle, AlertTriangle, X, Info } from "lucide-react";

type ToastType = "success" | "error" | "info";

interface ToastItem {
  id: string;
  type: ToastType;
  message: string;
}

interface ToastStore {
  toasts: ToastItem[];
  addToast: (type: ToastType, message: string) => void;
  removeToast: (id: string) => void;
}

export const useToastStore = create<ToastStore>((set) => ({
  toasts: [],
  addToast: (type, message) => {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2)}`;
    set((state) => ({
      toasts: [...state.toasts, { id, type, message }],
    }));
    // Auto-remove after 3 seconds
    setTimeout(() => {
      set((state) => ({
        toasts: state.toasts.filter((t) => t.id !== id),
      }));
    }, 3000);
  },
  removeToast: (id) => {
    set((state) => ({
      toasts: state.toasts.filter((t) => t.id !== id),
    }));
  },
}));

function ToastItemView({ toast }: { toast: ToastItem }) {
  const removeToast = useToastStore((s) => s.removeToast);

  const iconMap = {
    success: <CheckCircle size={16} className="text-green-600 shrink-0" />,
    error: <AlertTriangle size={16} className="text-red-600 shrink-0" />,
    info: <Info size={16} className="text-blue-600 shrink-0" />,
  };

  const bgMap = {
    success: "bg-green-50 border-green-500 shadow-[4px_4px_0_#22c55e]",
    error: "bg-red-50 border-red-500 shadow-[4px_4px_0_#ef4444]",
    info: "bg-blue-50 border-blue-500 shadow-[4px_4px_0_#3b82f6]",
  };

  return (
    <div
      className={`flex items-center gap-2 px-4 py-3 border-2 border-black ${bgMap[toast.type]}
        text-sm font-semibold text-black animate-slide-in`}
    >
      {iconMap[toast.type]}
      <span className="flex-1">{toast.message}</span>
      <button
        onClick={() => removeToast(toast.id)}
        className="p-0.5 hover:bg-black/10 transition-colors"
      >
        <X size={14} />
      </button>
    </div>
  );
}

export function ToastContainer() {
  const toasts = useToastStore((s) => s.toasts);

  if (toasts.length === 0) return null;

  return (
    <div className="fixed bottom-16 right-4 z-[60] flex flex-col gap-2 w-80">
      {toasts.map((toast) => (
        <ToastItemView key={toast.id} toast={toast} />
      ))}
    </div>
  );
}
