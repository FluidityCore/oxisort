import { getCurrentWindow } from "@tauri-apps/api/window";
import { createContext, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";

import { TitleBar } from "@/components/window/TitleBar";

type Frame = { slot: HTMLElement | null; setTitle: (title: string | null) => void };

const FrameContext = createContext<Frame>({ slot: null, setTitle: () => {} });

/**
 * The app's own window chrome, in place of the system title bar: a bar with the logo, a slot
 * for the screen's menus, the context title and the window buttons, above the screen itself.
 */
export function WindowFrame({ children }: { children: ReactNode }) {
  const [slot, setSlot] = useState<HTMLDivElement | null>(null);
  const [title, setTitle] = useState<string | null>(null);
  useEffect(() => {
    // The taskbar and Alt+Tab still show the window's own title.
    void getCurrentWindow()
      .setTitle(title ? `Oxisort — ${title}` : "Oxisort")
      .catch(() => {});
  }, [title]);
  const frame = useMemo(() => ({ slot, setTitle }), [slot]);
  return (
    <FrameContext.Provider value={frame}>
      <div className="flex h-screen flex-col">
        <TitleBar title={title} menuSlot={setSlot} />
        <div className="flex min-h-0 flex-1 flex-col">{children}</div>
      </div>
    </FrameContext.Provider>
  );
}

/** Puts a screen's menus in the title bar, for as long as the screen is shown. */
export function TitleBarMenus({ children }: { children: ReactNode }) {
  const { slot } = useContext(FrameContext);
  return slot ? createPortal(children, slot) : null;
}

/** Shows `title` (e.g. "RimWorld · Default") in the title bar while the caller is mounted. */
export function useWindowTitle(title: string | null) {
  const { setTitle } = useContext(FrameContext);
  useEffect(() => {
    setTitle(title);
    return () => setTitle(null);
  }, [title, setTitle]);
}
