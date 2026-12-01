import { defineLocale } from "./schema";
import common from "./zh-CN/common.json";
import errors from "./zh-CN/errors.json";
import fileSearch from "./zh-CN/fileSearch.json";
import app from "./zh-CN/app.json";
import toolbar from "./zh-CN/toolbar.json";
import settings from "./zh-CN/settings.json";
import mods from "./zh-CN/mods.json";
import integrity from "./zh-CN/integrity.json";
import issues from "./zh-CN/issues.json";
import language from "./zh-CN/language.json";
import lastSave from "./zh-CN/lastSave.json";
import loadTimes from "./zh-CN/loadTimes.json";
import savesBackup from "./zh-CN/savesBackup.json";
import recent from "./zh-CN/recent.json";
import log from "./zh-CN/log.json";
import history from "./zh-CN/history.json";
import replacements from "./zh-CN/replacements.json";
import rules from "./zh-CN/rules.json";
import steamcmd from "./zh-CN/steamcmd.json";
import textures from "./zh-CN/textures.json";
import troubleshooting from "./zh-CN/troubleshooting.json";
import updates from "./zh-CN/updates.json";
import workshop from "./zh-CN/workshop.json";
import acf from "./zh-CN/acf.json";
import github from "./zh-CN/github.json";
import instances from "./zh-CN/instances.json";
import appearance from "./zh-CN/appearance.json";
import editor from "./zh-CN/editor.json";
import patches from "./zh-CN/patches.json";
import portal from "./zh-CN/portal.json";

/** Simplified Chinese. Must define exactly the keys of `en`. */
export const zhCN = defineLocale<"other">()({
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
