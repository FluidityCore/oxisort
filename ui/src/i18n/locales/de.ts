import { defineLocale } from "./schema";
import common from "./de/common.json";
import errors from "./de/errors.json";
import fileSearch from "./de/fileSearch.json";
import app from "./de/app.json";
import toolbar from "./de/toolbar.json";
import settings from "./de/settings.json";
import mods from "./de/mods.json";
import integrity from "./de/integrity.json";
import issues from "./de/issues.json";
import language from "./de/language.json";
import lastSave from "./de/lastSave.json";
import loadTimes from "./de/loadTimes.json";
import savesBackup from "./de/savesBackup.json";
import recent from "./de/recent.json";
import log from "./de/log.json";
import history from "./de/history.json";
import replacements from "./de/replacements.json";
import rules from "./de/rules.json";
import steamcmd from "./de/steamcmd.json";
import textures from "./de/textures.json";
import troubleshooting from "./de/troubleshooting.json";
import updates from "./de/updates.json";
import workshop from "./de/workshop.json";
import acf from "./de/acf.json";
import github from "./de/github.json";
import instances from "./de/instances.json";
import appearance from "./de/appearance.json";
import editor from "./de/editor.json";
import patches from "./de/patches.json";
import portal from "./de/portal.json";

/** German. Must define exactly the keys of `en`. */
export const de = defineLocale<"one" | "other">()({
  common,
  errors,
  fileSearch,
  app,
  toolbar,
  settings,
  mods,
  integrity,
  issues,
  language,
  lastSave,
  loadTimes,
  savesBackup,
  log,
  recent,
  history,
  replacements,
  rules,
  steamcmd,
  textures,
  troubleshooting,
  updates,
  workshop,
  acf,
  github,
  instances,
  appearance,
  editor,
  patches,
  portal,
});
