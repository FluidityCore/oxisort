import type { GameInfo, GameSettings_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { useLaunchOptions } from "@/hooks/useLaunchOptions";

type LaunchSectionProps = {
  game: GameInfo;
  saved: GameSettings_Serialize;
  onSaved: () => void;
};

/** How Play starts the game: through Steam (when the game is on Steam) and extra arguments. */
export function LaunchSection({ game, saved, onSaved }: LaunchSectionProps) {
  const { viaSteam, setViaSteam, args, setArgs, error, save } = useLaunchOptions(
    game.id,
    saved,
    onSaved,
  );
  return (
    <section aria-labelledby="settings-launch" className="flex flex-col gap-2">
      <h3 id="settings-launch" className="text-sm font-medium">
        Launch
      </h3>
      {game.steam && (
        <label className="flex items-center gap-2 text-sm">
          <Checkbox checked={viaSteam} onCheckedChange={(next) => setViaSteam(next === true)} />
          Launch through Steam
        </label>
      )}
      <Input
        value={args}
        onChange={(e) => setArgs(e.target.value)}
        placeholder="Extra arguments, e.g. -popupwindow"
        aria-label="Custom arguments"
      />
      <p className="text-sm text-muted-foreground">
        Added after the game&apos;s own arguments. Use quotes around values with spaces.
      </p>
      {error && <p className="text-sm text-destructive">{error}</p>}
      <div className="flex justify-end">
        <Button onClick={() => void save()}>Save launch options</Button>
      </div>
    </section>
  );
}
