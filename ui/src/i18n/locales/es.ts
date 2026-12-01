import { defineLocale } from "./schema";
import common from "./es/common.json";
import errors from "./es/errors.json";
import fileSearch from "./es/fileSearch.json";
import app from "./es/app.json";
import toolbar from "./es/toolbar.json";
import settings from "./es/settings.json";
import mods from "./es/mods.json";
import integrity from "./es/integrity.json";
import issues from "./es/issues.json";
import language from "./es/language.json";
import lastSave from "./es/lastSave.json";
import loadTimes from "./es/loadTimes.json";
import savesBackup from "./es/savesBackup.json";
import recent from "./es/recent.json";
import log from "./es/log.json";
import history from "./es/history.json";
import replacements from "./es/replacements.json";
import rules from "./es/rules.json";
import steamcmd from "./es/steamcmd.json";
import textures from "./es/textures.json";
import troubleshooting from "./es/troubleshooting.json";
import updates from "./es/updates.json";
import workshop from "./es/workshop.json";
import acf from "./es/acf.json";
import github from "./es/github.json";
import instances from "./es/instances.json";
import appearance from "./es/appearance.json";
import editor from "./es/editor.json";
import patches from "./es/patches.json";
import portal from "./es/portal.json";

/** Spanish (Latin American). Must define exactly the keys of `en`. */
export const es = defineLocale<"one" | "many" | "other">()({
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
