import { AppUpdatesSection } from "@/components/settings/AppUpdatesSection";
import { AppearanceSections } from "@/components/settings/AppearanceSection";
import { EditorSection } from "@/components/settings/EditorSection";
import { LanguageSection } from "@/components/settings/LanguageSection";
import { SettingsPanel } from "@/components/settings/SettingsPanel";
import { StartupSection } from "@/components/settings/StartupSection";
import { SteamCmdSection } from "@/components/settings/SteamCmdSection";
import { ToddsSection } from "@/components/settings/ToddsSection";
import { WatchFoldersSection } from "@/components/settings/WatchFoldersSection";
import type { AppTab } from "@/components/settings/settingsPages";

/** The settings every game shares. Every page stays mounted so unsaved edits survive switching. */
export function AppSettingsPages({ tab }: { tab: AppTab | null }) {
  return (
    <>
      <SettingsPanel active={tab === "appearance"} plain>
        <AppearanceSections />
      </SettingsPanel>
      <SettingsPanel active={tab === "language"}>
        <LanguageSection />
      </SettingsPanel>
      <SettingsPanel active={tab === "behavior"}>
        <StartupSection />
        <WatchFoldersSection />
      </SettingsPanel>
      <SettingsPanel active={tab === "updates"}>
        <AppUpdatesSection />
      </SettingsPanel>
      <SettingsPanel active={tab === "steamcmd"}>
        <SteamCmdSection />
      </SettingsPanel>
      <SettingsPanel active={tab === "textures"}>
        <ToddsSection />
      </SettingsPanel>
      <SettingsPanel active={tab === "editor"}>
        <EditorSection />
      </SettingsPanel>
    </>
  );
}
