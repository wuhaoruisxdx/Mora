import { useMemo, useState } from "react";
import { FileImage, FileVideo, FileAudio } from "lucide-react";
import { convertFileSrc } from "@tauri-apps/api/core";
import type { FileItem, ViewMode, MediaType } from "@/types";
import { useDragSource } from "@/hooks/useDragAndDrop";
import { useFileStore } from "@/stores/fileStore";

interface MediaItemProps {
  file: FileItem;
  size: ViewMode;
  isSelected: boolean;
  onClick: (e: React.MouseEvent) => void;
  onContextMenu: (e: React.MouseEvent) => void;
}

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

const THUMB_BG: Record<MediaType, string> = {
  image: "bg-[#ff6b6b]/20",
  video: "bg-[#4ecdc4]/20",
  audio: "bg-[#a855f7]/20",
};

const ICON_COLOR: Record<MediaType, string> = {
  image: "text-[#ff6b6b]",
  video: "text-[#4ecdc4]",
  audio: "text-[#a855f7]",
};

const BADGE_BG: Record<MediaType, string> = {
  image: "bg-[#ff6b6b]",
  video: "bg-[#4ecdc4]",
  audio: "bg-[#a855f7]",
};

function MediaTypeIcon({ type, iconSize }: { type: MediaType; iconSize: number }) {
  const color = ICON_COLOR[type];
  switch (type) {
    case "image":
      return <FileImage size={iconSize} className={color} />;
    case "video":
      return <FileVideo size={iconSize} className={color} />;
    case "audio":
      return <FileAudio size={iconSize} className={color} />;
  }
}

export function MediaItem({
  file,
  size,
  isSelected,
  onClick,
  onContextMenu,
}: MediaItemProps) {
  const selectedFileIds = useFileStore((s) => s.selectedFileIds);

  // Build the list of IDs to drag: if the item is part of the selection,
  // drag all selected items; otherwise drag just this item.
  const dragIds = useMemo(() => {
    if (selectedFileIds.has(file.id)) {
      return Array.from(selectedFileIds);
    }
    return [file.id];
  }, [selectedFileIds, file.id]);

  const dragSource = useDragSource(dragIds);

  const iconSize = size === "xl" ? 48 : size === "lg" ? 36 : 24;

  // Build thumbnail URL: prefer thumbnail_path, fallback to local_path for images
  const thumbnailUrl = useMemo(() => {
    const src = file.thumbnail_path || file.local_path;
    if (src && file.media_type === "image") {
      try {
        return convertFileSrc(src);
      } catch {
        return null;
      }
    }
    return null;
  }, [file.thumbnail_path, file.local_path, file.media_type]);

  const [imgError, setImgError] = useState(false);

  return (
    <div
      className={`group bg-white border-2 p-2 cursor-pointer transition-all select-none
        ${
          isSelected
            ? "border-[#ffd700] shadow-[4px_4px_0_#ffd700]"
            : "border-black hover:border-black hover:shadow-[4px_4px_0_#000]"
        }`}
      onClick={onClick}
      onContextMenu={onContextMenu}
      draggable={dragSource.draggable}
      onDragStart={dragSource.onDragStart}
    >
      {/* Thumbnail / placeholder */}
      <div
        className={`aspect-square ${THUMB_BG[file.media_type]} border-2 border-black/10 flex items-center justify-center mb-2 overflow-hidden`}
      >
        {thumbnailUrl && !imgError ? (
          <img
            src={thumbnailUrl}
            className="w-full h-full object-cover"
            alt={file.name}
            loading="lazy"
            onError={() => setImgError(true)}
          />
        ) : (
          <MediaTypeIcon type={file.media_type} iconSize={iconSize} />
        )}
      </div>

      {/* File name */}
      <p
        className="text-xs font-bold text-black truncate"
        title={file.name}
      >
        {file.name}
      </p>

      {/* File size and type badge */}
      <div className="flex items-center gap-1 mt-1">
        <span className="text-[10px] text-gray-500 font-semibold">
          {formatSize(file.size)}
        </span>
        <span
          className={`text-[9px] font-bold text-white px-1.5 py-0.5 rounded-full uppercase ${BADGE_BG[file.media_type]}`}
        >
          {file.extension}
        </span>
      </div>
    </div>
  );
}
