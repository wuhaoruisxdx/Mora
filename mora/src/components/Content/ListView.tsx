import { useRef, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useVirtualizer } from "@tanstack/react-virtual";
import { FileImage, FileVideo, FileAudio } from "lucide-react";
import type { FileItem, MediaType } from "@/types";
import { useDragSource } from "@/hooks/useDragAndDrop";
import { useFileStore } from "@/stores/fileStore";

interface ListViewProps {
  files: FileItem[];
  selectedIds: Set<string>;
  onItemClick: (fileId: string, e: React.MouseEvent) => void;
  onItemContextMenu: (fileId: string, e: React.MouseEvent) => void;
}

const ROW_HEIGHT = 44;

const BADGE_BG: Record<MediaType, string> = {
  image: "bg-[#ff6b6b]",
  video: "bg-[#4ecdc4]",
  audio: "bg-[#a855f7]",
};

const THUMB_BG: Record<MediaType, string> = {
  image: "bg-[#ff6b6b]/20",
  video: "bg-[#4ecdc4]/20",
  audio: "bg-[#a855f7]/20",
};

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function formatDate(timestamp: number): string {
  const d = new Date(timestamp * 1000);
  return d.toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

function TypeIcon({ type }: { type: MediaType }) {
  switch (type) {
    case "image":
      return <FileImage size={16} className="text-[#ff6b6b]" />;
    case "video":
      return <FileVideo size={16} className="text-[#4ecdc4]" />;
    case "audio":
      return <FileAudio size={16} className="text-[#a855f7]" />;
  }
}

function ListRow({
  file,
  isSelected,
  onClick,
  onContextMenu,
}: {
  file: FileItem;
  isSelected: boolean;
  onClick: (e: React.MouseEvent) => void;
  onContextMenu: (e: React.MouseEvent) => void;
}) {
  const selectedFileIds = useFileStore((s) => s.selectedFileIds);

  const dragIds = useMemo(() => {
    if (selectedFileIds.has(file.id)) {
      return Array.from(selectedFileIds);
    }
    return [file.id];
  }, [selectedFileIds, file.id]);

  const dragSource = useDragSource(dragIds);

  return (
    <div
      className={`flex items-center gap-3 px-4 py-1.5 border-b border-black/10 transition-colors cursor-pointer group select-none
        ${
          isSelected
            ? "border-2 border-[#ffd700] bg-[#ffd700]/5"
            : "hover:bg-[#ffd700]/10"
        }`}
      onClick={onClick}
      onContextMenu={onContextMenu}
      draggable={dragSource.draggable}
      onDragStart={dragSource.onDragStart}
    >
      {/* Thumbnail placeholder */}
      <div
        className={`w-8 h-8 ${THUMB_BG[file.media_type]} border-2 border-black/10 flex items-center justify-center shrink-0`}
      >
        <TypeIcon type={file.media_type} />
      </div>

      {/* File name */}
      <span className="flex-1 text-sm font-semibold text-black truncate">
        {file.name}
      </span>

      {/* Extension badge */}
      <span
        className={`text-[9px] font-bold text-white px-1.5 py-0.5 rounded-full uppercase ${BADGE_BG[file.media_type]}`}
      >
        {file.extension}
      </span>

      {/* Size */}
      <span className="w-20 text-right text-xs text-gray-500 font-semibold">
        {formatSize(file.size)}
      </span>

      {/* Date */}
      <span className="w-28 text-right text-xs text-gray-500 font-semibold">
        {formatDate(file.updated_at)}
      </span>
    </div>
  );
}

export function ListView({
  files,
  selectedIds,
  onItemClick,
  onItemContextMenu,
}: ListViewProps) {
  const { t } = useTranslation();
  const parentRef = useRef<HTMLDivElement>(null);

  const virtualizer = useVirtualizer({
    count: files.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: 10,
  });

  return (
    <div className="flex flex-col h-full">
      {/* Table header */}
      <div className="flex items-center gap-3 px-4 py-2 border-b-2 border-black bg-gray-50 text-xs font-bold uppercase tracking-wider text-black shrink-0">
        <span className="w-8" />
        <span className="flex-1">{t('file.name')}</span>
        <span className="w-12 text-center">{t('file.type')}</span>
        <span className="w-20 text-right">{t('file.size')}</span>
        <span className="w-28 text-right">{t('file.modifiedAt')}</span>
      </div>

      {/* Virtual rows */}
      <div
        ref={parentRef}
        className="flex-1 overflow-y-auto"
        style={{ contain: "strict" }}
      >
        <div
          style={{
            height: virtualizer.getTotalSize(),
            width: "100%",
            position: "relative",
          }}
        >
          {virtualizer.getVirtualItems().map((virtualRow) => {
            const file = files[virtualRow.index];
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
                <ListRow
                  file={file}
                  isSelected={selectedIds.has(file.id)}
                  onClick={(e) => onItemClick(file.id, e)}
                  onContextMenu={(e) => onItemContextMenu(file.id, e)}
                />
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
