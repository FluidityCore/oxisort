import { ClipboardCopy, FileDown, FilePlus, FileUp, History, MoreHorizontal } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

type ListFileButtonsProps = {
  disabled: boolean;
  onImport: () => void;
  onAppend: () => void;
  onExport: () => void;
  onCopy: () => void;
  onHistory: () => void;
};

/** Load the active list from a mod list file, write it to one, or go back to a saved one. */
export function ListFileButtons(props: ListFileButtonsProps) {
  const { disabled, onImport, onAppend, onExport, onCopy, onHistory } = props;
  return (
    <>
      <Button variant="outline" size="sm" onClick={onImport} disabled={disabled}>
        <FileUp /> Import
      </Button>
      <Button variant="outline" size="sm" onClick={onExport} disabled={disabled}>
        <FileDown /> Export
      </Button>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="outline" size="sm" disabled={disabled} aria-label="More list actions">
            <MoreHorizontal />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem onSelect={onAppend}>
            <FilePlus /> Append from file
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={onCopy}>
            <ClipboardCopy /> Copy to clipboard
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <Button variant="outline" size="sm" onClick={onHistory} disabled={disabled}>
        <History /> History
      </Button>
    </>
  );
}
