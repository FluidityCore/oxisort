import type { CommunityRulesSource } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useCommunityRulesSource } from "@/hooks/useCommunityRulesSource";

type Props = {
  gameId: string;
  saved: CommunityRulesSource;
  onSaved: () => void;
};

type SourceFieldsProps = ReturnType<typeof useCommunityRulesSource>;

function SourceFields({ kind, setKind, value, setValue, error, setError }: SourceFieldsProps) {
  return (
    <>
      <select
        aria-label="Community rules source"
        className="border-input bg-background text-foreground focus-visible:ring-ring rounded-md border px-3 py-2 text-sm focus-visible:ring-2"
        value={kind}
        onChange={(event) => {
          setKind(event.target.value as CommunityRulesSource["kind"]);
          setError(null);
        }}
      >
        <option value="default">Default source</option>
        <option value="url">Custom URL</option>
        <option value="file">Local file</option>
      </select>
      {kind !== "default" && (
        <Input
          aria-label={kind === "url" ? "Community rules URL" : "Community rules file"}
          aria-invalid={error !== null}
          placeholder={kind === "url" ? "https://example.com/rules.json" : "Path to rules file"}
          value={value}
          onChange={(event) => {
            setValue(event.target.value);
            setError(null);
          }}
        />
      )}
    </>
  );
}

export function CommunityRulesSection({ gameId, saved, onSaved }: Props) {
  const source = useCommunityRulesSource(gameId, saved, onSaved);
  return (
    <section aria-labelledby="settings-community-rules" className="flex flex-col gap-2">
      <h3 id="settings-community-rules" className="text-sm font-medium">
        Community rules
      </h3>
      <SourceFields {...source} />
      {source.error && <p className="text-sm text-destructive">{source.error}</p>}
      <div className="flex justify-end">
        <Button onClick={() => void source.save()}>Save rules source</Button>
      </div>
    </section>
  );
}
