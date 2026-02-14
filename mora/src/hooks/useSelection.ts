import { useCallback } from "react";
import type { FileItem } from "@/types";
import { useFileStore } from "@/stores/fileStore";

interface UseSelectionReturn {
  selectedIds: Set<string>;
  handleClick: (fileId: string, event: React.MouseEvent) => void;
  selectAll: () => void;
  clearSelection: () => void;
}

/**
 * Selection hook that delegates to the fileStore for state management.
 *
 * Supports:
 *  - Plain click: select only this item
 *  - Ctrl/Cmd + click: toggle individual item
 *  - Shift + click: contiguous range from last clicked to current
 *  - Select all / clear
 */
export function useSelection(_files: FileItem[]): UseSelectionReturn {
  const selectedIds = useFileStore((s) => s.selectedFileIds);
  const selectFile = useFileStore((s) => s.selectFile);
  const selectRange = useFileStore((s) => s.selectRange);
  const selectAll = useFileStore((s) => s.selectAll);
  const clearSelection = useFileStore((s) => s.clearSelection);

  const handleClick = useCallback(
    (fileId: string, event: React.MouseEvent) => {
      if (event.shiftKey) {
        selectRange(fileId);
      } else if (event.ctrlKey || event.metaKey) {
        selectFile(fileId, true);
      } else {
        selectFile(fileId, false);
      }
    },
    [selectFile, selectRange],
  );

  return {
    selectedIds,
    handleClick,
    selectAll,
    clearSelection,
  };
}
