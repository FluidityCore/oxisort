import { useState } from "react";
import { Replace } from "lucide-react";

import { ReplacementsDialog } from "@/components/replacements/ReplacementsDialog";
import { Button } from "@/components/ui/button";
import type { Replacements } from "@/hooks/useReplacements";

type ReplacementsButtonProps = { replacements: Replacements; disabled: boolean };

/** Opens the replacements panel, with a count of the installed mods it lists. */
export function ReplacementsButton({ replacements, disabled }: ReplacementsButtonProps) {
  const [open, setOpen] = useState(false);
  const count = replacements.list.length;
  return (
    <>
      <Button variant="outline" size="sm" onClick={() => setOpen(true)} disabled={disabled}>
        <Replace /> Replacements{count > 0 ? ` (${count})` : ""}
      </Button>
      <ReplacementsDialog open={open} onOpenChange={setOpen} replacements={replacements} />
    </>
  );
}
