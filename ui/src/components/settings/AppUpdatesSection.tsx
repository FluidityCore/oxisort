import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { useAppUpdateSettings } from "@/hooks/useAppUpdate";

export function AppUpdatesSection() {
  const { enabled, version, checking, setStartupCheck, check } = useAppUpdateSettings();
  return (
    <section aria-labelledby="settings-app-updates" className="flex flex-col gap-3">
      <h3 id="settings-app-updates" className="text-sm font-medium">
        About / Updates
      </h3>
      <p className="text-sm text-muted-foreground">Oxisort {version}</p>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox
          checked={enabled}
          onCheckedChange={(next) => void setStartupCheck(next === true)}
        />
        Check for updates on start
      </label>
      <div>
        <Button variant="outline" disabled={checking} onClick={() => void check()}>
          {checking ? "Checking…" : "Check for updates"}
        </Button>
      </div>
    </section>
  );
}
