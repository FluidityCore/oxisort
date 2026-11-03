import { useState } from "react";

type Layout = "cards" | "list";
const KEY = "oxisort.instanceLayout";

function load(): Layout {
  try {
    return localStorage.getItem(KEY) === "list" ? "list" : "cards";
  } catch {
    return "cards";
  }
}

export function useInstanceLayout() {
  const [layout, setLayout] = useState<Layout>(load);
  const change = (next: Layout) => {
    setLayout(next);
    try {
      localStorage.setItem(KEY, next);
    } catch {
      /* The layout still works when storage is unavailable. */
    }
  };
  return { layout, change };
}
