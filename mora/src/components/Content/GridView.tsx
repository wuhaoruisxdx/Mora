import { useRef, useCallback } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import type { FileItem, ViewMode } from "@/types";
import { MediaItem } from "./MediaItem";

interface GridViewProps {
  files: FileItem[];
  viewMode: ViewMode;
  selectedIds: Set<string>;
  onItemClick: (fileId: string, e: React.MouseEvent) => void;
  onItemContextMenu: (fileId: string, e: React.MouseEvent) => void;
}

/** Minimum column widths per grid view mode. */
const COL_MIN: Record<string, number> = {
  xl: 280,
  lg: 160,
  md: 96,
};

/** Gap between grid items (px). */
const GAP = 16;

/** Estimated row height per view mode (item + gap). */
const ROW_HEIGHT: Record<string, number> = {
  xl: 340,
  lg: 220,
  md: 140,
};

export function GridView({
  files,
  viewMode,
  selectedIds,
  onItemClick,
  onItemContextMenu,
}: GridViewProps) {
  const parentRef = useRef<HTMLDivElement>(null);

  const minWidth = COL_MIN[viewMode] ?? 160;

  // Calculate column count from the parent width.
  const getColumnCount = useCallback(() => {
    if (!parentRef.current) return 1;
    const containerWidth = parentRef.current.clientWidth - GAP; // subtract padding
    return Math.max(1, Math.floor((containerWidth + GAP) / (minWidth + GAP)));
  }, [minWidth]);

  const columnCount = getColumnCount();
  const rowCount = Math.ceil(files.length / columnCount);
  const estimatedHeight = ROW_HEIGHT[viewMode] ?? 220;

  const virtualizer = useVirtualizer({
    count: rowCount,
    getScrollElement: () => parentRef.current,
    estimateSize: () => estimatedHeight,
    overscan: 3,
  });

  return (
    <div
      ref={parentRef}
      className="flex-1 overflow-y-auto p-4"
      style={{ contain: "strict", height: "100%" }}
    >
      <div
        style={{
          height: virtualizer.getTotalSize(),
          width: "100%",
          position: "relative",
        }}
      >
        {virtualizer.getVirtualItems().map((virtualRow) => {
          const startIndex = virtualRow.index * columnCount;
          const rowFiles = files.slice(startIndex, startIndex + columnCount);

          return (
            <div
              key={virtualRow.key}
              style={{
                position: "absolute",
                top: 0,
                left: 0,
                width: "100%",
                height: virtualRow.size,
                transform: `translateY(${virtualRow.start}px)`,
              }}
            >
              <div
                className="grid"
                style={{
                  gridTemplateColumns: `repeat(auto-fill, minmax(${minWidth}px, 1fr))`,
                  gap: `${GAP}px`,
                }}
              >
                {rowFiles.map((file) => (
                  <MediaItem
                    key={file.id}
                    file={file}
                    size={viewMode}
                    isSelected={selectedIds.has(file.id)}
                    onClick={(e) => onItemClick(file.id, e)}
                    onContextMenu={(e) => onItemContextMenu(file.id, e)}
                  />
                ))}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
