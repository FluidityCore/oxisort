import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useDefaultLayout, type LayoutStorage } from "react-resizable-panels";

import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@/components/ui/resizable";

const LAYOUT_ID = "oxisort.workspace";

// Storage can be blocked; the sizes then last until the app closes.
const storage: LayoutStorage = {
  getItem: (key) => {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  },
  setItem: (key, value) => {
    try {
      localStorage.setItem(key, value);
    } catch {
      // Nothing to do: the layout just isn't remembered.
    }
  },
};

const HANDLE_CLASS = "after:w-2 hover:bg-ring/60";
const PANEL_CLASS = "flex min-h-0";

type WorkspacePanelsProps = { inactive: ReactNode; active: ReactNode; details: ReactNode };

/**
 * The inactive list, the active list and the mod details side by side, with
 * draggable dividers. Double-clicking a divider restores the default sizes.
 */
export function WorkspacePanels({ inactive, active, details }: WorkspacePanelsProps) {
  const { t } = useTranslation();
  const layout = useDefaultLayout({ id: LAYOUT_ID, storage });
  return (
    <ResizablePanelGroup orientation="horizontal" {...layout}>
      <ResizablePanel id="inactive" defaultSize="37" minSize="200px" className={PANEL_CLASS}>
        {inactive}
      </ResizablePanel>
      <ResizableHandle aria-label={t("app.workspace.resizeLists")} className={HANDLE_CLASS} />
      <ResizablePanel id="active" defaultSize="38" minSize="200px" className={PANEL_CLASS}>
        {active}
      </ResizablePanel>
      <ResizableHandle aria-label={t("app.workspace.resizeDetails")} className={HANDLE_CLASS} />
      <ResizablePanel
        id="details"
        defaultSize="25"
        minSize="240px"
        maxSize="50"
        className={PANEL_CLASS}
      >
        {details}
      </ResizablePanel>
    </ResizablePanelGroup>
  );
}
