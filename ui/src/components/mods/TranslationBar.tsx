import { Languages } from "lucide-react";

import { Button } from "@/components/ui/button";
import { CATALOG_NEEDED } from "@/lib/translations";

type TranslationBarProps = {
  shown: boolean;
  /** `true` while the status is shown but the Workshop database is missing. */
  catalogNeeded: boolean;
  onToggle: () => void;
  onAdd: () => void;
};

/** Options for mods with installed translations: mark them, or activate the translations. */
export function TranslationBar({ shown, catalogNeeded, onToggle, onAdd }: TranslationBarProps) {
  return (
    <div className="flex items-center gap-2 border-b px-3 py-1" data-testid="translation-bar">
      <Button
        variant={shown ? "secondary" : "ghost"}
        size="xs"
        aria-pressed={shown}
        onClick={onToggle}
      >
        <Languages /> Show translation status
      </Button>
      <Button variant="ghost" size="xs" onClick={onAdd}>
        Add translations
      </Button>
      {shown && catalogNeeded && (
        <p className="text-xs text-muted-foreground" role="status">
          {CATALOG_NEEDED}
        </p>
      )}
    </div>
  );
}
