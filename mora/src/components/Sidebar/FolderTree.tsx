import { useState, useCallback, type MouseEvent } from "react";
import { FolderIcon, ChevronRight, ChevronDown, Plus } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { FolderNode } from "@/types";
import { useFolderStore } from "@/stores/folderStore";
import { ContextMenu } from "@/components/ContextMenu/ContextMenu";
import { ConfirmDialog } from "@/components/Dialogs/ConfirmDialog";

interface ContextMenuState {
  x: number;
  y: number;
  folderId: string;
  folderName: string;
  parentId: string | null;
}

interface TreeNodeProps {
  node: FolderNode;
  depth: number;
}

function TreeNode({ node, depth }: TreeNodeProps) {
  const currentFolderId = useFolderStore((s) => s.currentFolderId);
  const expandedFolderIds = useFolderStore((s) => s.expandedFolderIds);
  const selectFolder = useFolderStore((s) => s.selectFolder);
  const toggleExpand = useFolderStore((s) => s.toggleExpand);

  const hasChildren = node.children.length > 0;
  const isSelected = node.id === currentFolderId;
  const isExpanded = expandedFolderIds.has(node.id);

  const syncDot =
    node.sync_status === "pending"
      ? "bg-yellow-400"
      : node.sync_status === "conflict"
        ? "bg-[#ff6b6b]"
        : "";

  const handleClick = () => {
    selectFolder(node.id);
    if (hasChildren) {
      toggleExpand(node.id);
    }
  };

  const handleChevronClick = (e: MouseEvent) => {
    e.stopPropagation();
    toggleExpand(node.id);
  };

  return (
    <div>
      <button
        onClick={handleClick}
        data-folder-id={node.id}
        data-folder-name={node.name}
        data-folder-parent-id={node.parent_id ?? ""}
        className={`folder-tree-node w-full flex items-center gap-1 py-1 pr-2 text-sm font-semibold text-left
          hover:bg-[#ffd700]/20 transition-colors
          ${isSelected ? "bg-[#ffd700]/30 border-l-[3px] border-[#ffd700]" : ""}`}
        style={{ paddingLeft: `${depth * 16 + 12}px` }}
      >
        {/* Expand / collapse arrow */}
        <span
          className="w-4 h-4 flex items-center justify-center shrink-0"
          onClick={hasChildren ? handleChevronClick : undefined}
        >
          {hasChildren ? (
            isExpanded ? (
              <ChevronDown size={14} className="text-black" />
            ) : (
              <ChevronRight size={14} className="text-black" />
            )
          ) : null}
        </span>

        {/* Folder icon */}
        <FolderIcon
          size={14}
          className={`shrink-0 ${isSelected ? "text-[#ffd700] fill-[#ffd700]" : "text-gray-600"}`}
        />

        {/* Name */}
        <span className="truncate">{node.name}</span>

        {/* Sync status dot */}
        {syncDot && (
          <span className={`w-2 h-2 rounded-full ${syncDot} shrink-0 ml-auto`} />
        )}
      </button>

      {/* Children */}
      {isExpanded && hasChildren && (
        <div>
          {node.children.map((child) => (
            <TreeNode
              key={child.id}
              node={child}
              depth={depth + 1}
            />
          ))}
        </div>
      )}
    </div>
  );
}

export function FolderTree() {
  const { t } = useTranslation();
  const folderTree = useFolderStore((s) => s.folderTree);
  const createFolder = useFolderStore((s) => s.createFolder);
  const renameFolder = useFolderStore((s) => s.renameFolder);
  const deleteFolder = useFolderStore((s) => s.deleteFolder);
  const addFavorite = useFolderStore((s) => s.addFavorite);
  const removeFavorite = useFolderStore((s) => s.removeFavorite);
  const isFavorite = useFolderStore((s) => s.isFavorite);

  const [contextMenu, setContextMenu] = useState<ContextMenuState | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<{
    folderId: string;
    folderName: string;
  } | null>(null);

  const handleContextMenu = useCallback((e: MouseEvent<HTMLDivElement>) => {
    const target = (e.target as HTMLElement).closest<HTMLElement>(".folder-tree-node");
    if (!target) return;

    e.preventDefault();
    const folderId = target.dataset.folderId ?? "";
    const folderName = target.dataset.folderName ?? "";
    const parentId = target.dataset.folderParentId || null;

    setContextMenu({
      x: e.clientX,
      y: e.clientY,
      folderId,
      folderName,
      parentId,
    });
  }, []);

  const closeContextMenu = useCallback(() => {
    setContextMenu(null);
  }, []);

  const handleNewSubfolder = useCallback(() => {
    if (!contextMenu) return;
    const name = window.prompt("New folder name:");
    if (name && name.trim()) {
      createFolder(contextMenu.folderId, name.trim());
    }
    closeContextMenu();
  }, [contextMenu, createFolder, closeContextMenu]);

  const handleRename = useCallback(() => {
    if (!contextMenu) return;
    const newName = window.prompt("Rename folder:", contextMenu.folderName);
    if (newName && newName.trim() && newName.trim() !== contextMenu.folderName) {
      renameFolder(contextMenu.folderId, newName.trim());
    }
    closeContextMenu();
  }, [contextMenu, renameFolder, closeContextMenu]);

  const handleToggleFavorite = useCallback(() => {
    if (!contextMenu) return;
    if (isFavorite(contextMenu.folderId)) {
      removeFavorite(contextMenu.folderId);
    } else {
      addFavorite(contextMenu.folderId);
    }
    closeContextMenu();
  }, [contextMenu, isFavorite, addFavorite, removeFavorite, closeContextMenu]);

  const handleDeleteRequest = useCallback(() => {
    if (!contextMenu) return;
    setConfirmDelete({
      folderId: contextMenu.folderId,
      folderName: contextMenu.folderName,
    });
    closeContextMenu();
  }, [contextMenu, closeContextMenu]);

  const handleDeleteConfirm = useCallback(() => {
    if (!confirmDelete) return;
    deleteFolder(confirmDelete.folderId);
    setConfirmDelete(null);
  }, [confirmDelete, deleteFolder]);

  const handleNewRootFolder = useCallback(() => {
    const name = window.prompt("New folder name:");
    if (name && name.trim()) {
      createFolder(null, name.trim());
    }
  }, [createFolder]);

  const contextMenuItems = contextMenu
    ? [
        { label: t('folder.newSubfolder'), onClick: handleNewSubfolder },
        { label: t('contextMenu.rename'), onClick: handleRename },
        {
          label: isFavorite(contextMenu.folderId)
            ? t('folder.removeFavorite')
            : t('folder.addFavorite'),
          onClick: handleToggleFavorite,
        },
        {
          label: t('contextMenu.delete'),
          onClick: handleDeleteRequest,
          danger: true,
        },
      ]
    : [];

  return (
    <div className="flex-1 overflow-y-auto" onContextMenu={handleContextMenu}>
      {/* Section header */}
      <div className="flex items-center gap-2 px-3 py-2 mb-1">
        <FolderIcon size={14} className="text-black" />
        <span className="text-xs font-bold uppercase tracking-wider text-black">
          {t('sidebar.allFolders')}
        </span>
        <button
          onClick={handleNewRootFolder}
          className="ml-auto p-0.5 hover:bg-[#ffd700]/30 transition-colors border-2 border-transparent
            hover:border-black rounded-full"
          title={t('sidebar.newFolder')}
        >
          <Plus size={14} className="text-black" />
        </button>
      </div>

      {/* Tree nodes */}
      <div>
        {folderTree.length === 0 ? (
          <p className="px-4 py-3 text-xs text-gray-400 font-semibold">
            {t('folder.emptyFolder')}
          </p>
        ) : (
          folderTree.map((node) => (
            <TreeNode
              key={node.id}
              node={node}
              depth={0}
            />
          ))
        )}
      </div>

      {/* Context menu */}
      {contextMenu && (
        <ContextMenu
          x={contextMenu.x}
          y={contextMenu.y}
          items={contextMenuItems}
          onClose={closeContextMenu}
        />
      )}

      {/* Delete confirmation dialog */}
      <ConfirmDialog
        open={!!confirmDelete}
        title={t('folder.delete')}
        message={t('folder.deleteConfirm', { name: confirmDelete?.folderName ?? "" })}
        confirmLabel={t('contextMenu.delete')}
        danger
        onConfirm={handleDeleteConfirm}
        onCancel={() => setConfirmDelete(null)}
      />
    </div>
  );
}
