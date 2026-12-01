import { defineLocale } from "./schema";
import common from "./ko/common.json";
import errors from "./ko/errors.json";
import fileSearch from "./ko/fileSearch.json";
import app from "./ko/app.json";
import toolbar from "./ko/toolbar.json";
import settings from "./ko/settings.json";
import mods from "./ko/mods.json";
import integrity from "./ko/integrity.json";
import issues from "./ko/issues.json";
import language from "./ko/language.json";
import lastSave from "./ko/lastSave.json";
import loadTimes from "./ko/loadTimes.json";
import savesBackup from "./ko/savesBackup.json";
import recent from "./ko/recent.json";
import log from "./ko/log.json";
import history from "./ko/history.json";
import replacements from "./ko/replacements.json";
import rules from "./ko/rules.json";
import steamcmd from "./ko/steamcmd.json";
import textures from "./ko/textures.json";
import troubleshooting from "./ko/troubleshooting.json";
import updates from "./ko/updates.json";
import workshop from "./ko/workshop.json";
import acf from "./ko/acf.json";
import github from "./ko/github.json";
import instances from "./ko/instances.json";
import appearance from "./ko/appearance.json";
import editor from "./ko/editor.json";
import patches from "./ko/patches.json";
import portal from "./ko/portal.json";

/** Korean. Must define exactly the keys of `en`. */
export const ko = defineLocale<"other">()({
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
