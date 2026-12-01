import { defineLocale } from "./schema";
import common from "./fr/common.json";
import errors from "./fr/errors.json";
import fileSearch from "./fr/fileSearch.json";
import app from "./fr/app.json";
import toolbar from "./fr/toolbar.json";
import settings from "./fr/settings.json";
import mods from "./fr/mods.json";
import integrity from "./fr/integrity.json";
import issues from "./fr/issues.json";
import language from "./fr/language.json";
import lastSave from "./fr/lastSave.json";
import loadTimes from "./fr/loadTimes.json";
import savesBackup from "./fr/savesBackup.json";
import recent from "./fr/recent.json";
import log from "./fr/log.json";
import history from "./fr/history.json";
import replacements from "./fr/replacements.json";
import rules from "./fr/rules.json";
import steamcmd from "./fr/steamcmd.json";
import textures from "./fr/textures.json";
import troubleshooting from "./fr/troubleshooting.json";
import updates from "./fr/updates.json";
import workshop from "./fr/workshop.json";
import acf from "./fr/acf.json";
import github from "./fr/github.json";
import instances from "./fr/instances.json";
import appearance from "./fr/appearance.json";
import editor from "./fr/editor.json";
import patches from "./fr/patches.json";
import portal from "./fr/portal.json";

/** French. Must define exactly the keys of `en`. */
export const fr = defineLocale<"one" | "many" | "other">()({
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
