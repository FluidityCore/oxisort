import { LoaderCircle } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { commands, type GithubReleases, type Release } from "@/bindings";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import type { GithubMods, ReleaseTarget } from "@/hooks/useGithubMods";
import { describeError } from "@/lib/messages";

/** Picks the release and zip file of a GitHub repository to install, or to change a mod to. */
export function GithubReleaseDialog({ github }: { github: GithubMods }) {
  const { target, setTarget } = github;
  return (
    <Dialog open={target !== null} onOpenChange={(open) => !open && setTarget(null)}>
      <DialogContent>{target && <ReleasePicker target={target} github={github} />}</DialogContent>
    </Dialog>
  );
}

const SELECT_CLASS =
  "h-8 w-full rounded-md border border-input bg-background px-2 text-sm dark:bg-input/30";

function startingRepo(target: ReleaseTarget): string {
  return target.kind === "install" ? target.repo : target.mod.repo;
}

/** The asset the mod already uses when the release has one by that name, else its first. */
function pickAsset(release: Release | undefined, target: ReleaseTarget): string {
  const names = release?.assets.map((asset) => asset.name) ?? [];
  const same = target.kind === "switch" ? target.mod.asset : "";
  return names.includes(same) ? same : (names[0] ?? "");
}

function useReleases(target: ReleaseTarget) {
  const [found, setFound] = useState<GithubReleases | null>(null);
  const [loading, setLoading] = useState(false);
  const [tag, setTag] = useState("");
  const [asset, setAsset] = useState("");
  const find = async (address: string) => {
    setLoading(true);
    const result = await commands.githubReleases(address.trim());
    setLoading(false);
    if (result.status === "error") {
      toast.error(describeError(result.error));
      return;
    }
    const first = result.data.releases[0];
    setFound(result.data);
    setTag(first?.tag ?? "");
    setAsset(pickAsset(first, target));
  };
  const choose = (next: string) => {
    setTag(next);
    setAsset(
      pickAsset(
        found?.releases.find((release) => release.tag === next),
        target,
      ),
    );
  };
  return { found, loading, tag, asset, setAsset, find, choose };
}

function ReleasePicker({ target, github }: { target: ReleaseTarget; github: GithubMods }) {
  const { t } = useTranslation();
  const [repo, setRepo] = useState(startingRepo(target));
  const [applying, setApplying] = useState(false);
  const { found, loading, tag, asset, setAsset, find, choose } = useReleases(target);
  useEffect(() => {
    if (startingRepo(target)) void find(startingRepo(target));
    // Only when the dialog opens: later searches come from the button.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const unchanged =
    target.kind === "switch" && tag === target.mod.tag && asset === target.mod.asset;
  const apply = async () => {
    if (!found) return;
    setApplying(true);
    const done = await github.apply(target, tag, asset, found.repo);
    setApplying(false);
    if (done) github.setTarget(null);
  };
  return (
    <>
      <DialogHeader>
        <DialogTitle>
          {target.kind === "install"
            ? t("github.release.installTitle")
            : t("github.release.switchTitle", { name: target.mod.name })}
        </DialogTitle>
        <DialogDescription>{t("github.release.description")}</DialogDescription>
      </DialogHeader>
      {target.kind === "install" && (
        <RepoForm repo={repo} loading={loading} onRepo={setRepo} onFind={() => void find(repo)} />
      )}
      {found && found.releases.length === 0 && (
        <p className="text-sm text-muted-foreground">{t("github.release.noReleases")}</p>
      )}
      {found && found.releases.length > 0 && (
        <Choices
          found={found}
          target={target}
          tag={tag}
          asset={asset}
          onTag={choose}
          onAsset={setAsset}
        />
      )}
      <DialogFooter>
        <Button disabled={!tag || !asset || unchanged || applying} onClick={() => void apply()}>
          {applying && <LoaderCircle className="animate-spin" />}
          {target.kind === "install" ? t("github.release.install") : t("github.release.change")}
        </Button>
      </DialogFooter>
    </>
  );
}

type RepoFormProps = {
  repo: string;
  loading: boolean;
  onRepo: (repo: string) => void;
  onFind: () => void;
};

function RepoForm({ repo, loading, onRepo, onFind }: RepoFormProps) {
  const { t } = useTranslation();
  return (
    <form
      className="flex items-center gap-2"
      onSubmit={(event) => {
        event.preventDefault();
        onFind();
      }}
    >
      <Input
        className="min-w-0 flex-1"
        value={repo}
        placeholder={t("github.release.repoPlaceholder")}
        aria-label={t("github.release.repoLabel")}
        onChange={(event) => onRepo(event.target.value)}
      />
      <Button type="submit" variant="outline" disabled={loading || repo.trim() === ""}>
        {loading && <LoaderCircle className="animate-spin" />}
        {t("github.release.find")}
      </Button>
    </form>
  );
}

type ChoicesProps = {
  found: GithubReleases;
  target: ReleaseTarget;
  tag: string;
  asset: string;
  onTag: (tag: string) => void;
  onAsset: (asset: string) => void;
};

function Choices({ found, target, tag, asset, onTag, onAsset }: ChoicesProps) {
  const { t } = useTranslation();
  const installedTag = target.kind === "switch" ? target.mod.tag : null;
  const assets = found.releases.find((release) => release.tag === tag)?.assets ?? [];
  const label = (release: Release) =>
    [
      release.name === release.tag ? release.tag : `${release.tag} — ${release.name}`,
      release.prerelease ? `(${t("github.release.prerelease")})` : "",
      release.tag === installedTag ? `[${t("github.release.installed")}]` : "",
    ]
      .filter(Boolean)
      .join(" ");
  return (
    <div className="flex flex-col gap-2">
      <label className="flex flex-col gap-1 text-sm">
        {t("github.release.versionLabel")}
        <select
          className={SELECT_CLASS}
          value={tag}
          onChange={(event) => onTag(event.target.value)}
        >
          {found.releases.map((release) => (
            <option key={release.tag} value={release.tag}>
              {label(release)}
            </option>
          ))}
        </select>
      </label>
      <label className="flex flex-col gap-1 text-sm">
        {t("github.release.assetLabel")}
        <select
          className={SELECT_CLASS}
          value={asset}
          onChange={(event) => onAsset(event.target.value)}
        >
          {assets.map((item) => (
            <option key={item.name} value={item.name}>
              {item.name}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
}
