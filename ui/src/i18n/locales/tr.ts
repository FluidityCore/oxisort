import { defineLocale } from "./schema";
import common from "./tr/common.json";
import errors from "./tr/errors.json";
import fileSearch from "./tr/fileSearch.json";
import app from "./tr/app.json";
import toolbar from "./tr/toolbar.json";
import settings from "./tr/settings.json";
import mods from "./tr/mods.json";
import integrity from "./tr/integrity.json";
import issues from "./tr/issues.json";
import language from "./tr/language.json";
import lastSave from "./tr/lastSave.json";
import loadTimes from "./tr/loadTimes.json";
import savesBackup from "./tr/savesBackup.json";
import recent from "./tr/recent.json";
import log from "./tr/log.json";
import history from "./tr/history.json";
import replacements from "./tr/replacements.json";
import rules from "./tr/rules.json";
import steamcmd from "./tr/steamcmd.json";
import textures from "./tr/textures.json";
import troubleshooting from "./tr/troubleshooting.json";
import updates from "./tr/updates.json";
import workshop from "./tr/workshop.json";
import acf from "./tr/acf.json";
import github from "./tr/github.json";
import instances from "./tr/instances.json";
import appearance from "./tr/appearance.json";
import editor from "./tr/editor.json";
import patches from "./tr/patches.json";
import portal from "./tr/portal.json";

/** Turkish. Must define exactly the keys of `en`. */
export const tr = defineLocale<"one" | "other">()({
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
