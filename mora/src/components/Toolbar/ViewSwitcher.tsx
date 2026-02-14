import { Grid3X3, Grid2X2, LayoutGrid, List } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ViewMode } from "@/types";
import { useFileStore } from "@/stores/fileStore";

interface ViewOption {
  mode: ViewMode;
  icon: React.ReactNode;
  labelKey: string;
}

const viewOptions: ViewOption[] = [
  { mode: "xl", icon: <Grid3X3 size={16} />, labelKey: "toolbar.viewXl" },
  { mode: "lg", icon: <Grid2X2 size={16} />, labelKey: "toolbar.viewLg" },
  { mode: "md", icon: <LayoutGrid size={16} />, labelKey: "toolbar.viewMd" },
  { mode: "sm", icon: <List size={16} />, labelKey: "toolbar.viewSm" },
];

export function ViewSwitcher() {
  const { t } = useTranslation();
  const viewMode = useFileStore((s) => s.viewMode);
  const setViewMode = useFileStore((s) => s.setViewMode);

  return (
    <div className="flex items-center border-2 border-black rounded-full overflow-hidden">
      {viewOptions.map((opt) => {
        const isActive = opt.mode === viewMode;
        return (
          <button
            key={opt.mode}
            onClick={() => setViewMode(opt.mode)}
            title={t(opt.labelKey)}
            className={`p-1.5 transition-colors border-r-2 border-black last:border-r-0 font-bold
              ${
                isActive
                  ? "bg-[#ffd700] text-black"
                  : "bg-white text-gray-600 hover:bg-gray-100"
              }`}
          >
            {opt.icon}
          </button>
        );
      })}
    </div>
  );
}
