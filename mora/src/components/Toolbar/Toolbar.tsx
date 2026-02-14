import { SyncButton } from "./SyncButton";
import { Breadcrumb } from "./Breadcrumb";
import { ViewSwitcher } from "./ViewSwitcher";

export function Toolbar() {
  return (
    <header className="flex items-center justify-between px-4 py-2 bg-white border-b-2 border-black select-none">
      {/* Left: Sync */}
      <div className="flex items-center gap-3">
        <SyncButton />
      </div>

      {/* Center: Breadcrumb */}
      <div className="flex-1 flex justify-center">
        <Breadcrumb />
      </div>

      {/* Right: View Switcher */}
      <div className="flex items-center gap-3">
        <ViewSwitcher />
      </div>
    </header>
  );
}
