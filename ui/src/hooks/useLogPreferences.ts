import { useState } from "react";

function useRememberedFlag(key: string, fallback: boolean) {
  const [value, setValue] = useState(() => {
    try {
      const saved = localStorage.getItem(key);
      return saved === null ? fallback : saved === "true";
    } catch {
      return fallback;
    }
  });
  const toggle = () => {
    setValue(!value);
    try {
      localStorage.setItem(key, String(!value));
    } catch {
      // The preference still applies for this view.
    }
  };
  return { value, toggle };
}

export function useLogPreferences() {
  const numbers = useRememberedFlag("oxisort.logLineNumbers", true);
  const wrap = useRememberedFlag("oxisort.logWrapLines", true);
  return { numbers, wrap };
}
