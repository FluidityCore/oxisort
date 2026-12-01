import { defineLocale } from "./schema";
import common from "./ja/common.json";
import errors from "./ja/errors.json";
import fileSearch from "./ja/fileSearch.json";
import app from "./ja/app.json";
import toolbar from "./ja/toolbar.json";
import settings from "./ja/settings.json";
import mods from "./ja/mods.json";
import integrity from "./ja/integrity.json";
import issues from "./ja/issues.json";
import language from "./ja/language.json";
import lastSave from "./ja/lastSave.json";
import loadTimes from "./ja/loadTimes.json";
import savesBackup from "./ja/savesBackup.json";
import recent from "./ja/recent.json";
import log from "./ja/log.json";
import history from "./ja/history.json";
import replacements from "./ja/replacements.json";
import rules from "./ja/rules.json";
import steamcmd from "./ja/steamcmd.json";
import textures from "./ja/textures.json";
import troubleshooting from "./ja/troubleshooting.json";
import updates from "./ja/updates.json";
import workshop from "./ja/workshop.json";
import acf from "./ja/acf.json";
import github from "./ja/github.json";
import instances from "./ja/instances.json";
import appearance from "./ja/appearance.json";
import editor from "./ja/editor.json";
import patches from "./ja/patches.json";
import portal from "./ja/portal.json";

/** Japanese. Must define exactly the keys of `en`. */
export const ja = defineLocale<"other">()({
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
