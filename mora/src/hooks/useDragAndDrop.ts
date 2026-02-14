import { useCallback, useRef, useState } from "react";

const MIME_TYPE = "application/mora-files";

interface DragSourceReturn {
  draggable: true;
  onDragStart: (e: React.DragEvent) => void;
}

interface DropTargetReturn {
  onDragOver: (e: React.DragEvent) => void;
  onDragLeave: (e: React.DragEvent) => void;
  onDrop: (e: React.DragEvent) => void;
  isOver: boolean;
}

/**
 * Returns props to spread on a draggable element.
 * Serialises the given file IDs into the dataTransfer object.
 */
export function useDragSource(fileIds: string[]): DragSourceReturn {
  const onDragStart = useCallback(
    (e: React.DragEvent) => {
      e.dataTransfer.setData(MIME_TYPE, JSON.stringify(fileIds));
      e.dataTransfer.effectAllowed = "copyMove";
    },
    [fileIds],
  );

  return {
    draggable: true,
    onDragStart,
  };
}

/**
 * Returns props to spread on a drop-target element.
 * Calls `onDrop` with the array of file IDs when a valid drop occurs.
 */
export function useDropTarget(
  _folderId: string,
  onDrop: (fileIds: string[]) => void,
): DropTargetReturn {
  const [isOver, setIsOver] = useState(false);
  const dragCounter = useRef(0);

  const onDragOver = useCallback((e: React.DragEvent) => {
    if (e.dataTransfer.types.includes(MIME_TYPE)) {
      e.preventDefault();
      e.dataTransfer.dropEffect = "move";
      // Use the counter approach for enter tracking
      if (dragCounter.current === 0) {
        dragCounter.current = 1;
        setIsOver(true);
      }
    }
  }, []);

  const onDragLeave = useCallback((_e: React.DragEvent) => {
    dragCounter.current -= 1;
    if (dragCounter.current <= 0) {
      dragCounter.current = 0;
      setIsOver(false);
    }
  }, []);

  const handleDrop = useCallback(
    (e: React.DragEvent) => {
      e.preventDefault();
      dragCounter.current = 0;
      setIsOver(false);

      const raw = e.dataTransfer.getData(MIME_TYPE);
      if (!raw) return;

      try {
        const ids = JSON.parse(raw) as string[];
        onDrop(ids);
      } catch {
        console.error("Failed to parse mora drag data");
      }
    },
    [onDrop],
  );

  return {
    onDragOver,
    onDragLeave,
    onDrop: handleDrop,
    isOver,
  };
}
