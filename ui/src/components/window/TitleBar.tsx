import { getCurrentWindow } from "@tauri-apps/api/window";
import { Copy, Minus, Square, X } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";

import logo from "@/assets/logo.png";
import { cn } from "@/lib/utils";

type TitleBarProps = {
  title: string | null;
  /** Where screens put their menus. */
  menuSlot: (element: HTMLDivElement | null) => void;
};

/** Dragging the empty parts moves the window and double-clicking them maximizes it. */
export function TitleBar({ title, menuSlot }: TitleBarProps) {
  return (
    <div
      data-tauri-drag-region
      data-testid="title-bar"
      className="flex h-9 shrink-0 items-center border-b bg-muted/40 select-none"
    >
      <img src={logo} alt="" className="pointer-events-none mx-2.5 size-4" />
      <div ref={menuSlot} className="flex items-center" />
      <div
        data-tauri-drag-region
        className="min-w-0 flex-1 truncate px-4 text-center text-xs text-muted-foreground"
      >
        {title ?? "Oxisort"}
      </div>
      <WindowButtons />
    </div>
  );
}

/** Whether the window is maximized, kept up to date as it's resized. */
function useMaximized(): boolean {
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    const window = getCurrentWindow();
    const update = () => void window.isMaximized().then(setMaximized, () => {});
    update();
    const unlisten = window.onResized(update);
    return () =>
      void unlisten.then(
        (stop) => stop(),
        () => {},
      );
  }, []);
  return maximized;
}

function WindowButtons() {
  const { t } = useTranslation();
  const maximized = useMaximized();
  const window = getCurrentWindow();
  return (
    <div className="flex h-full">
      <WindowButton label={t("app.window.minimize")} onClick={() => void window.minimize()}>
        <Minus />
      </WindowButton>
      <WindowButton
        label={t(maximized ? "app.window.restore" : "app.window.maximize")}
        onClick={() => void window.toggleMaximize()}
      >
        {maximized ? <Copy className="-scale-x-100" /> : <Square className="size-3.5" />}
      </WindowButton>
      {/* Closing goes through the usual close request, so unsaved changes are still asked about. */}
      <WindowButton label={t("app.window.close")} onClick={() => void window.close()} danger>
        <X />
      </WindowButton>
    </div>
  );
}

type WindowButtonProps = {
  label: string;
  onClick: () => void;
  danger?: boolean;
  children: ReactNode;
};

function WindowButton({ label, onClick, danger = false, children }: WindowButtonProps) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onClick}
      className={cn(
        "flex h-full w-11 items-center justify-center text-muted-foreground transition-colors outline-none focus-visible:bg-muted [&_svg]:size-4",
        danger ? "hover:bg-destructive hover:text-white" : "hover:bg-muted hover:text-foreground",
      )}
    >
      {children}
    </button>
  );
}
