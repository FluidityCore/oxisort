import { defineLocale } from "./schema";
import common from "./ru/common.json";
import errors from "./ru/errors.json";
import fileSearch from "./ru/fileSearch.json";
import app from "./ru/app.json";
import toolbar from "./ru/toolbar.json";
import settings from "./ru/settings.json";
import mods from "./ru/mods.json";
import integrity from "./ru/integrity.json";
import issues from "./ru/issues.json";
import language from "./ru/language.json";
import lastSave from "./ru/lastSave.json";
import loadTimes from "./ru/loadTimes.json";
import savesBackup from "./ru/savesBackup.json";
import recent from "./ru/recent.json";
import log from "./ru/log.json";
import history from "./ru/history.json";
import replacements from "./ru/replacements.json";
import rules from "./ru/rules.json";
import steamcmd from "./ru/steamcmd.json";
import textures from "./ru/textures.json";
import troubleshooting from "./ru/troubleshooting.json";
import updates from "./ru/updates.json";
import workshop from "./ru/workshop.json";
import acf from "./ru/acf.json";
import github from "./ru/github.json";
import instances from "./ru/instances.json";
import appearance from "./ru/appearance.json";
import editor from "./ru/editor.json";
import patches from "./ru/patches.json";
import portal from "./ru/portal.json";

/** Russian. Must define exactly the keys of `en`. */
export const ru = defineLocale<"one" | "few" | "many" | "other">()({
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
