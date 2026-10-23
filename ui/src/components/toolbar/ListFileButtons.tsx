import { FileDown, FileUp } from "lucide-react";

import { Button } from "@/components/ui/button";

type ListFileButtonsProps = {
  disabled: boolean;
  onImport: () => void;
  onExport: () => void;
};

/** Load the active list from a mod list file, or write it to one. */
export function ListFileButtons({ disabled, onImport, onExport }: ListFileButtonsProps) {
  return (
    <>
      <Button variant="outline" size="sm" onClick={onImport} disabled={disabled}>
        <FileUp /> Import
      </Button>
      <Button variant="outline" size="sm" onClick={onExport} disabled={disabled}>
        <FileDown /> Export
      </Button>
    </>
  );
}
