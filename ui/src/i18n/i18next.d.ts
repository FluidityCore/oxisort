import type { resources } from "./index";

// Makes `t("some.key")` fail the type check when the key isn't in the English dictionary.
declare module "i18next" {
  interface CustomTypeOptions {
    defaultNS: "translation";
    resources: (typeof resources)["en"];
  }
}
