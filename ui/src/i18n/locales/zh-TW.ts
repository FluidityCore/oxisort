import { defineLocale } from "./schema";
import common from "./zh-TW/common.json";
import errors from "./zh-TW/errors.json";
import fileSearch from "./zh-TW/fileSearch.json";
import app from "./zh-TW/app.json";
import toolbar from "./zh-TW/toolbar.json";
import settings from "./zh-TW/settings.json";
import mods from "./zh-TW/mods.json";
import integrity from "./zh-TW/integrity.json";
import issues from "./zh-TW/issues.json";
import language from "./zh-TW/language.json";
import lastSave from "./zh-TW/lastSave.json";
import loadTimes from "./zh-TW/loadTimes.json";
import savesBackup from "./zh-TW/savesBackup.json";
import recent from "./zh-TW/recent.json";
import log from "./zh-TW/log.json";
import history from "./zh-TW/history.json";
import replacements from "./zh-TW/replacements.json";
import rules from "./zh-TW/rules.json";
import steamcmd from "./zh-TW/steamcmd.json";
import textures from "./zh-TW/textures.json";
import troubleshooting from "./zh-TW/troubleshooting.json";
import updates from "./zh-TW/updates.json";
import workshop from "./zh-TW/workshop.json";
import acf from "./zh-TW/acf.json";
import github from "./zh-TW/github.json";
import instances from "./zh-TW/instances.json";
import appearance from "./zh-TW/appearance.json";
import editor from "./zh-TW/editor.json";
import patches from "./zh-TW/patches.json";
import portal from "./zh-TW/portal.json";

/** Traditional Chinese. Must define exactly the keys of `en`. */
export const zhTW = defineLocale<"other">()({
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
