import { defineLocale } from "./schema";
import common from "./pt-BR/common.json";
import errors from "./pt-BR/errors.json";
import fileSearch from "./pt-BR/fileSearch.json";
import app from "./pt-BR/app.json";
import toolbar from "./pt-BR/toolbar.json";
import settings from "./pt-BR/settings.json";
import mods from "./pt-BR/mods.json";
import integrity from "./pt-BR/integrity.json";
import issues from "./pt-BR/issues.json";
import language from "./pt-BR/language.json";
import lastSave from "./pt-BR/lastSave.json";
import loadTimes from "./pt-BR/loadTimes.json";
import savesBackup from "./pt-BR/savesBackup.json";
import recent from "./pt-BR/recent.json";
import log from "./pt-BR/log.json";
import history from "./pt-BR/history.json";
import replacements from "./pt-BR/replacements.json";
import rules from "./pt-BR/rules.json";
import steamcmd from "./pt-BR/steamcmd.json";
import textures from "./pt-BR/textures.json";
import troubleshooting from "./pt-BR/troubleshooting.json";
import updates from "./pt-BR/updates.json";
import workshop from "./pt-BR/workshop.json";
import acf from "./pt-BR/acf.json";
import github from "./pt-BR/github.json";
import instances from "./pt-BR/instances.json";
import appearance from "./pt-BR/appearance.json";
import editor from "./pt-BR/editor.json";
import patches from "./pt-BR/patches.json";
import portal from "./pt-BR/portal.json";

/** Brazilian Portuguese. Must define exactly the keys of `en`. */
export const ptBR = defineLocale<"one" | "many" | "other">()({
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
