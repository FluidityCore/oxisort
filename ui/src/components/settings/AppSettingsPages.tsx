import { AppUpdatesSection } from "@/components/settings/AppUpdatesSection";
import { AppearanceSections } from "@/components/settings/AppearanceSection";
import { DiagnosticLogSection } from "@/components/settings/DiagnosticLogSection";
import { EditorSection } from "@/components/settings/EditorSection";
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
      <SettingsPanel active={tab === "appearance"}>
        <AppearanceSections />
      </SettingsPanel>
      <SettingsPanel active={tab === "behavior"}>
        <StartupSection />
        <WatchFoldersSection />
        <AppUpdatesSection />
        <EditorSection />
        <DiagnosticLogSection />
      </SettingsPanel>
      <SettingsPanel active={tab === "steamcmd"}>
        <SteamCmdSection />
      </SettingsPanel>
      <SettingsPanel active={tab === "textures"}>
        <ToddsSection />
      </SettingsPanel>
    </>
  );
}
