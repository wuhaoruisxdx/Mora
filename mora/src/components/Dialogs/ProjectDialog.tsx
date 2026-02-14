import { useState } from "react";
import { FolderOpen, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useProjectStore } from "@/stores/projectStore";

interface ProjectDialogProps {
  open: boolean;
  onClose: () => void;
}

export function ProjectDialog({ open, onClose }: ProjectDialogProps) {
  const { t } = useTranslation();
  const createProject = useProjectStore((s) => s.createProject);

  const [name, setName] = useState("");
  const [rootPath, setRootPath] = useState("");
  const [loading, setLoading] = useState(false);

  const handleSelectDir = async () => {
    try {
      const { open: openDialog } = await import(
        "@tauri-apps/plugin-dialog"
      );
      const selected = await openDialog({
        directory: true,
        multiple: false,
        title: t("project.selectDir"),
      });
      if (selected && typeof selected === "string") {
        setRootPath(selected);
        // Auto-fill name from directory name if empty
        if (!name) {
          const dirName = selected.split(/[/\\]/).filter(Boolean).pop();
          if (dirName) {
            setName(dirName);
          }
        }
      }
    } catch (e) {
      console.error("Failed to open directory dialog:", e);
    }
  };

  const handleSubmit = async () => {
    if (!name.trim() || !rootPath.trim()) return;
    setLoading(true);
    try {
      await createProject(name.trim(), rootPath.trim());
      setName("");
      setRootPath("");
      onClose();
    } catch (e) {
      console.error("Failed to create project:", e);
    } finally {
      setLoading(false);
    }
  };

  const handleClose = () => {
    setName("");
    setRootPath("");
    onClose();
  };

  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40">
      <div
        className="bg-white border-2 border-black shadow-[6px_6px_0_#ffd700] w-[440px] max-w-[90vw]"
      >
        {/* Header */}
        <div className="flex items-center justify-between px-4 py-3 border-b-2 border-black">
          <h2 className="text-sm font-bold uppercase tracking-wider">
            {t("project.create")}
          </h2>
          <button
            onClick={handleClose}
            className="p-1 hover:bg-black/10 transition-colors"
          >
            <X size={16} />
          </button>
        </div>

        {/* Body */}
        <div className="p-4 space-y-4">
          {/* Name input */}
          <div>
            <label className="block text-xs font-bold uppercase tracking-wider mb-1">
              {t("project.name")}
            </label>
            <input
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder={t("project.name")}
              className="w-full px-3 py-2 border-2 border-black text-sm font-semibold
                focus:outline-none focus:shadow-[3px_3px_0_#ffd700]"
            />
          </div>

          {/* Directory selector */}
          <div>
            <label className="block text-xs font-bold uppercase tracking-wider mb-1">
              {t("project.path")}
            </label>
            <div className="flex items-center gap-2">
              <input
                type="text"
                value={rootPath}
                readOnly
                placeholder={t("project.selectDir")}
                className="flex-1 px-3 py-2 border-2 border-black text-sm font-semibold
                  bg-gray-50 focus:outline-none"
              />
              <button
                onClick={handleSelectDir}
                className="px-3 py-2 border-2 border-black font-bold text-sm
                  hover:bg-[#ffd700]/30 transition-colors hover:shadow-[3px_3px_0_#000]
                  active:shadow-none active:translate-x-[3px] active:translate-y-[3px]"
              >
                <FolderOpen size={16} />
              </button>
            </div>
            {rootPath && (
              <p className="text-xs text-gray-500 mt-1 truncate" title={rootPath}>
                {rootPath}
              </p>
            )}
          </div>
        </div>

        {/* Footer */}
        <div className="flex items-center justify-end gap-2 px-4 py-3 border-t-2 border-black">
          <button
            onClick={handleClose}
            className="px-4 py-2 border-2 border-black font-bold text-sm
              hover:bg-gray-100 transition-colors"
          >
            {t("dialog.cancel")}
          </button>
          <button
            onClick={handleSubmit}
            disabled={!name.trim() || !rootPath.trim() || loading}
            className="px-4 py-2 border-2 border-black font-bold text-sm bg-[#ffd700]
              hover:shadow-[3px_3px_0_#000] transition-all
              active:shadow-none active:translate-x-[3px] active:translate-y-[3px]
              disabled:opacity-50 disabled:cursor-not-allowed disabled:shadow-none"
          >
            {loading ? t("project.scanning") : t("dialog.confirm")}
          </button>
        </div>
      </div>
    </div>
  );
}
