import { LoaderCircle } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { useSteamCmd } from "@/hooks/useSteamCmd";

/** Installs SteamCMD, which downloads Workshop mods without the Steam client, and sets it up. */
export function SteamCmdSection() {
  const { info, folder, setFolder, validate, setValidate, busy, install, save, clearCache } =
    useSteamCmd();
  return (
    <section aria-labelledby="settings-steamcmd" className="flex flex-col gap-2">
      <h3 id="settings-steamcmd" className="text-sm font-medium">
        SteamCMD
      </h3>
      <p className="text-sm text-muted-foreground">
        Valve&apos;s command-line tool. It downloads Workshop mods without the Steam client, so
        installs that aren&apos;t from Steam (GOG, DRM-free) can still get and update them.
      </p>
      <div className="flex items-center justify-between gap-2">
        <p className="text-sm" data-testid="steamcmd-status">
          {info === null ? "Checking…" : info.installed ? "Installed" : "Not installed"}
        </p>
        <div className="flex gap-2">
          {info?.installed && (
            <Button variant="outline" onClick={() => void clearCache()} disabled={busy}>
              Clear cache
            </Button>
          )}
          <Button variant="outline" onClick={() => void install()} disabled={info === null || busy}>
            {busy && <LoaderCircle className="animate-spin" />}
            {info?.installed ? "Reinstall SteamCMD" : "Install SteamCMD"}
          </Button>
        </div>
      </div>
      <Input
        value={folder}
        onChange={(e) => setFolder(e.target.value)}
        placeholder={info?.folder ?? "SteamCMD folder"}
        aria-label="SteamCMD folder"
      />
      <p className="text-sm text-muted-foreground">
        Where SteamCMD and its downloads are kept. Leave empty to use Oxisort&apos;s own folder.
      </p>
      <label className="flex items-center gap-2 text-sm">
        <Checkbox checked={validate} onCheckedChange={(next) => setValidate(next === true)} />
        Validate downloads
      </label>
      <div className="flex justify-end">
        <Button onClick={() => void save(folder.trim() || null)} disabled={info === null || busy}>
          Save SteamCMD options
        </Button>
      </div>
    </section>
  );
}
