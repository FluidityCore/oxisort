import { LoaderCircle } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { useTodds } from "@/hooks/useTodds";

/** Installs todds, which converts mod textures to DDS, and sets it up. */
export function ToddsSection() {
  const { info, overwrite, setOverwrite, dryRun, setDryRun, busy, install, save } = useTodds();
  return (
    <section aria-labelledby="settings-todds" className="flex flex-col gap-2">
      <h3 id="settings-todds" className="text-sm font-medium">
        Texture optimization (todds)
      </h3>
      <p className="text-sm text-muted-foreground">
        todds converts mod textures to DDS, which load faster and use less video memory. It is
        downloaded from GitHub (MPL-2.0) and run as a separate program. The game needs a mod that
        loads DDS textures.
      </p>
      <div className="flex items-center justify-between gap-2">
        <p className="text-sm" data-testid="todds-status">
          {describe(info)}
        </p>
        <Button variant="outline" onClick={() => void install()} disabled={info === null || busy}>
          {busy && <LoaderCircle className="animate-spin" />}
          {info?.installed ? "Reinstall todds" : "Install todds"}
        </Button>
      </div>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={overwrite} onCheckedChange={(next) => setOverwrite(next === true)} />
        Overwrite existing .dds textures
      </label>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={dryRun} onCheckedChange={(next) => setDryRun(next === true)} />
        Dry run (only list what would be done)
      </label>
      <div className="flex justify-end">
        <Button onClick={() => void save()} disabled={info === null || busy}>
          Save todds options
        </Button>
      </div>
    </section>
  );
}

function describe(info: ReturnType<typeof useTodds>["info"]): string {
  if (info === null) return "Checking…";
  if (!info.installed) return "Not installed";
  return info.version ? `Installed (${info.version})` : "Installed";
}
