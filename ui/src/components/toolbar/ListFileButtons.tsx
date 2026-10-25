import { FileDown, FileUp, History } from "lucide-react";

import { Button } from "@/components/ui/button";

type ListFileButtonsProps = {
  disabled: boolean;
  onImport: () => void;
  onExport: () => void;
  onHistory: () => void;
};

/** Load the active list from a mod list file, write it to one, or go back to a saved one. */
export function ListFileButtons({ disabled, onImport, onExport, onHistory }: ListFileButtonsProps) {
  return (
    <>
      <Button variant="outline" size="sm" onClick={onImport} disabled={disabled}>
        <FileUp /> Import
      </Button>
      <Button variant="outline" size="sm" onClick={onExport} disabled={disabled}>
        <FileDown /> Export
      </Button>
      <Button variant="outline" size="sm" onClick={onHistory} disabled={disabled}>
        <History /> History
      </Button>
    </>
  );
}
