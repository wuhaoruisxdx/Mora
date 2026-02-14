import { useEffect } from "react";
import { Sidebar } from "./components/Sidebar/Sidebar";
import { ContentArea } from "./components/Content/ContentArea";
import { Toolbar } from "./components/Toolbar/Toolbar";
import { StatusBar } from "./components/StatusBar/StatusBar";
import { ToastContainer } from "./components/Toast/Toast";
import { useFileStore } from "./stores/fileStore";

function App() {
  const deleteFiles = useFileStore((s) => s.deleteFiles);
  const selectedFileIds = useFileStore((s) => s.selectedFileIds);

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      // Don't intercept shortcuts when typing in an input/textarea
      const target = e.target as HTMLElement;
      if (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable) {
        return;
      }

      // F2: Rename selected file (only when exactly 1 file is selected)
      if (e.key === "F2" && selectedFileIds.size === 1) {
        e.preventDefault();
        const fileId = Array.from(selectedFileIds)[0];
        const files = useFileStore.getState().files;
        const file = files.find(f => f.id === fileId);
        if (file) {
          const newName = window.prompt("Enter new name:", file.name);
          if (newName && newName !== file.name) {
            useFileStore.getState().renameFile(fileId, newName);
          }
        }
      }

      // Delete key: Delete selected files
      if (e.key === "Delete" && selectedFileIds.size > 0) {
        e.preventDefault();
        const ids = Array.from(selectedFileIds);
        deleteFiles(ids);
      }

      // Escape: Clear selection
      if (e.key === "Escape") {
        useFileStore.getState().clearSelection();
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [selectedFileIds, deleteFiles]);

  return (
    <div className="flex flex-col h-screen w-screen overflow-hidden bg-gray-50">
      {/* Toolbar */}
      <Toolbar />

      {/* Main body: Sidebar + Content */}
      <div className="flex flex-1 overflow-hidden">
        <Sidebar />
        <ContentArea />
      </div>

      {/* Status bar */}
      <StatusBar />

      {/* Toast notifications */}
      <ToastContainer />
    </div>
  );
}

export default App;
