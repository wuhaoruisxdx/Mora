import { useEffect, useState, useCallback } from "react";
import { FolderOpen } from "lucide-react";
import { useTranslation } from "react-i18next";
import { GridView } from "./GridView";
import { ListView } from "./ListView";
import { useFileStore } from "@/stores/fileStore";
import { useFolderStore } from "@/stores/folderStore";
import { useSelection } from "@/hooks/useSelection";
import {
  ContextMenu,
  type ContextMenuItem,
} from "@/components/ContextMenu/ContextMenu";

interface ContextMenuState {
  x: number;
  y: number;
  fileId: string | null;
}

export function ContentArea() {
  const { t } = useTranslation();
  const files = useFileStore((s) => s.files);
  const viewMode = useFileStore((s) => s.viewMode);
  const isLoading = useFileStore((s) => s.isLoading);
  const loadFiles = useFileStore((s) => s.loadFiles);
  const deleteFiles = useFileStore((s) => s.deleteFiles);
  const renameFile = useFileStore((s) => s.renameFile);
  const selectAll = useFileStore((s) => s.selectAll);
  const currentFolderId = useFolderStore((s) => s.currentFolderId);

  const { selectedIds, handleClick, clearSelection } = useSelection(files);

  const [contextMenu, setContextMenu] = useState<ContextMenuState | null>(null);

  // Load files when currentFolderId changes
  useEffect(() => {
    if (currentFolderId) {
      loadFiles(currentFolderId);
    }
  }, [currentFolderId, loadFiles]);

  // Keyboard shortcut: Ctrl+A to select all
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key === "a") {
        e.preventDefault();
        selectAll();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [selectAll]);

  const handleEmptyAreaClick = useCallback(
    (e: React.MouseEvent) => {
      // Only clear selection when clicking directly on the main area,
      // not on a child item.
      if (e.target === e.currentTarget) {
        clearSelection();
      }
    },
    [clearSelection],
  );

  const handleItemContextMenu = useCallback(
    (fileId: string, e: React.MouseEvent) => {
      e.preventDefault();
      // If the right-clicked item isn't selected, select it
      if (!selectedIds.has(fileId)) {
        handleClick(fileId, e);
      }
      setContextMenu({ x: e.clientX, y: e.clientY, fileId });
    },
    [selectedIds, handleClick],
  );

  const handleBackgroundContextMenu = useCallback(
    (e: React.MouseEvent) => {
      if (e.target === e.currentTarget) {
        e.preventDefault();
        clearSelection();
        setContextMenu({ x: e.clientX, y: e.clientY, fileId: null });
      }
    },
    [clearSelection],
  );

  const closeContextMenu = useCallback(() => {
    setContextMenu(null);
  }, []);

  // Build context menu items based on what was right-clicked
  const contextMenuItems: ContextMenuItem[] = contextMenu
    ? contextMenu.fileId
      ? [
          {
            label:
              selectedIds.size > 1
                ? `${t('contextMenu.rename')} (${selectedIds.size} selected)`
                : t('contextMenu.rename'),
            disabled: selectedIds.size > 1,
            onClick: () => {
              if (contextMenu.fileId) {
                const file = files.find((f) => f.id === contextMenu.fileId);
                if (file) {
                  const newName = window.prompt("Enter new name:", file.name);
                  if (newName && newName !== file.name) {
                    renameFile(file.id, newName);
                  }
                }
              }
              closeContextMenu();
            },
          },
          {
            label:
              selectedIds.size > 1
                ? `${t('contextMenu.delete')} ${selectedIds.size} files`
                : t('contextMenu.delete'),
            danger: true,
            onClick: () => {
              const ids = Array.from(selectedIds);
              if (ids.length > 0) {
                deleteFiles(ids);
              }
              closeContextMenu();
            },
          },
          {
            label: t('toolbar.selectAll'),
            onClick: () => {
              selectAll();
              closeContextMenu();
            },
          },
        ]
      : [
          {
            label: t('toolbar.selectAll'),
            onClick: () => {
              selectAll();
              closeContextMenu();
            },
          },
        ]
    : [];

  // No folder selected -- show empty state
  if (!currentFolderId) {
    return (
      <main className="flex-1 flex flex-col items-center justify-center bg-gray-50 select-none">
        <div className="bg-white border-2 border-black shadow-[6px_6px_0_#ffd700] p-10 flex flex-col items-center gap-4">
          <FolderOpen size={56} className="text-gray-300" />
          <p className="text-lg font-bold text-black">{t('file.noFolderSelected')}</p>
          <p className="text-sm text-gray-500 font-semibold">
            {t('file.pickFolder')}
          </p>
        </div>
      </main>
    );
  }

  // Loading state - show skeleton grid
  if (isLoading) {
    const skeletonCount = viewMode === "sm" ? 8 : viewMode === "md" ? 12 : 6;
    return (
      <main className="flex-1 overflow-hidden bg-gray-50 p-4">
        {viewMode === "sm" ? (
          // List skeleton
          <div className="space-y-2">
            {Array.from({ length: skeletonCount }).map((_, i) => (
              <div key={i} className="flex items-center gap-3 px-4 py-2 bg-white border-2 border-black/10 animate-pulse">
                <div className="w-8 h-8 bg-gray-200 rounded" />
                <div className="flex-1 h-4 bg-gray-200 rounded" />
                <div className="w-16 h-4 bg-gray-200 rounded" />
                <div className="w-20 h-4 bg-gray-200 rounded" />
              </div>
            ))}
          </div>
        ) : (
          // Grid skeleton
          <div
            className="grid gap-4"
            style={{
              gridTemplateColumns: `repeat(auto-fill, minmax(${
                viewMode === "xl" ? 280 : viewMode === "lg" ? 160 : 96
              }px, 1fr))`,
            }}
          >
            {Array.from({ length: skeletonCount }).map((_, i) => (
              <div key={i} className="bg-white border-2 border-black/10 p-2 animate-pulse">
                <div className="aspect-square bg-gray-200 mb-2" />
                <div className="h-3 bg-gray-200 rounded w-3/4" />
                <div className="h-2 bg-gray-200 rounded w-1/2 mt-1.5" />
              </div>
            ))}
          </div>
        )}
      </main>
    );
  }

  // Empty folder state
  if (files.length === 0) {
    return (
      <main className="flex-1 flex flex-col items-center justify-center bg-gray-50 select-none">
        <div className="bg-white border-2 border-black shadow-[6px_6px_0_#ffd700] p-10 flex flex-col items-center gap-4">
          <FolderOpen size={56} className="text-gray-300" />
          <p className="text-lg font-bold text-black">{t('file.noFiles')}</p>
          <p className="text-sm text-gray-500 font-semibold">
            {t('file.dropHint')}
          </p>
        </div>
      </main>
    );
  }

  return (
    <main
      className="flex-1 overflow-hidden bg-gray-50 relative"
      onClick={handleEmptyAreaClick}
      onContextMenu={handleBackgroundContextMenu}
    >
      {viewMode === "sm" ? (
        <ListView
          files={files}
          selectedIds={selectedIds}
          onItemClick={handleClick}
          onItemContextMenu={handleItemContextMenu}
        />
      ) : (
        <GridView
          files={files}
          viewMode={viewMode}
          selectedIds={selectedIds}
          onItemClick={handleClick}
          onItemContextMenu={handleItemContextMenu}
        />
      )}

      {contextMenu && (
        <ContextMenu
          x={contextMenu.x}
          y={contextMenu.y}
          items={contextMenuItems}
          onClose={closeContextMenu}
        />
      )}
    </main>
  );
}
