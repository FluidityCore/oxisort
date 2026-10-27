import { useState } from "react";

import { missingOfficial } from "@/lib/officialContent";
import { listToSave, type ModListState } from "@/state/modListReducer";

/** Saves the list, asking first when official content it needs isn't installed. */
export function useOfficialContentCheck(state: ModListState, save: () => Promise<boolean>) {
  const [missing, setMissing] = useState<string[]>([]);

  const request = () => {
    if (state.status !== "ready") return;
    const absent = missingOfficial(state.scan.report.official, listToSave(state));
    if (absent.length > 0) setMissing(absent);
    else void save();
  };

  const saveAnyway = () => {
    setMissing([]);
    void save();
  };

  return { missing, request, saveAnyway, cancel: () => setMissing([]) };
}
