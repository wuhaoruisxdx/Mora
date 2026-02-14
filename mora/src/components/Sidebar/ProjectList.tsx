import { useState } from "react";
import {
  FolderRoot,
  Plus,
  Trash2,
  RefreshCw,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { useProjectStore } from "@/stores/projectStore";
import { ProjectDialog } from "@/components/Dialogs/ProjectDialog";
import { ConfirmDialog } from "@/components/Dialogs/ConfirmDialog";

export function ProjectList() {
  const { t } = useTranslation();
  const projects = useProjectStore((s) => s.projects);
  const currentProjectId = useProjectStore((s) => s.currentProjectId);
  const selectProject = useProjectStore((s) => s.selectProject);
  const deleteProject = useProjectStore((s) => s.deleteProject);
  const refreshProject = useProjectStore((s) => s.refreshProject);

  const [dialogOpen, setDialogOpen] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState<{
    id: string;
    name: string;
  } | null>(null);

  return (
    <>
      <div className="px-3 py-2">
        {/* Header */}
        <div className="flex items-center gap-2 mb-2">
          <FolderRoot size={14} className="text-black" />
          <span className="text-xs font-bold uppercase tracking-wider text-black">
            {t("project.title")}
          </span>
          <button
            onClick={() => setDialogOpen(true)}
            className="ml-auto p-0.5 hover:bg-[#ffd700]/30 transition-colors border-2 border-transparent
              hover:border-black rounded-full"
            title={t("project.create")}
          >
            <Plus size={14} className="text-black" />
          </button>
        </div>

        {/* Project list */}
        {projects.length === 0 ? (
          <p className="text-xs text-gray-400 font-semibold py-1">
            {t("project.noProjects")}
          </p>
        ) : (
          <div className="space-y-0.5">
            {projects.map((project) => {
              const isSelected = project.id === currentProjectId;
              return (
                <div
                  key={project.id}
                  className={`group flex items-center gap-1.5 py-1 px-2 text-sm font-semibold cursor-pointer
                    transition-colors rounded-sm
                    ${
                      isSelected
                        ? "bg-[#ffd700]/30 border-l-[3px] border-[#ffd700]"
                        : "hover:bg-[#ffd700]/20"
                    }`}
                  onClick={() => selectProject(project.id)}
                >
                  <FolderRoot
                    size={14}
                    className={`shrink-0 ${isSelected ? "text-[#ffd700]" : "text-gray-600"}`}
                  />
                  <span className="truncate flex-1">{project.name}</span>

                  {/* Action buttons (visible on hover) */}
                  <div className="hidden group-hover:flex items-center gap-0.5">
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        refreshProject(project.id);
                      }}
                      className="p-0.5 hover:bg-black/10 rounded-sm"
                      title={t("project.refresh")}
                    >
                      <RefreshCw size={12} className="text-gray-500" />
                    </button>
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        setConfirmDelete({
                          id: project.id,
                          name: project.name,
                        });
                      }}
                      className="p-0.5 hover:bg-[#ff6b6b]/20 rounded-sm"
                      title={t("project.delete")}
                    >
                      <Trash2 size={12} className="text-gray-500" />
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {/* Create project dialog */}
      <ProjectDialog
        open={dialogOpen}
        onClose={() => setDialogOpen(false)}
      />

      {/* Delete confirmation */}
      <ConfirmDialog
        open={!!confirmDelete}
        title={t("project.delete")}
        message={t("project.deleteConfirm", {
          name: confirmDelete?.name ?? "",
        })}
        confirmLabel={t("contextMenu.delete")}
        danger
        onConfirm={() => {
          if (confirmDelete) {
            deleteProject(confirmDelete.id);
          }
          setConfirmDelete(null);
        }}
        onCancel={() => setConfirmDelete(null)}
      />
    </>
  );
}
