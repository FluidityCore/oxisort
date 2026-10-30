import type { en } from "./en";

type PluralCategory = "zero" | "one" | "two" | "few" | "many" | "other";

/** `exported_one` becomes `exported_<category>` for each category the language has; other keys stay. */
type ForCategories<
  Key,
  Category extends PluralCategory,
> = Key extends `${infer Base}_${PluralCategory}` ? `${Base}_${Category}` : Key;

type Shape<Source, Category extends PluralCategory> = {
  [Key in keyof Source as ForCategories<Key, Category>]: Source[Key] extends string
    ? string
    : Shape<Source[Key], Category>;
};

/**
 * The dictionary of a language whose plural forms are `Category`: exactly the keys of `en`,
 * with every plural key written once per category the language needs (e.g. Russian has four).
 */
export type Locale<Category extends PluralCategory> = Shape<typeof en, Category>;

/** Marks the keys a dictionary has beyond the expected ones as `never`, so they fail the check. */
type NoExtra<Given, Expected> = {
  [Key in keyof Given]: Key extends keyof Expected
    ? Given[Key] extends string
      ? unknown
      : NoExtra<Given[Key], Expected[Key]>
    : never;
};

/** Fails the type check when a dictionary misses a key of `en` or adds one `en` doesn't have. */
export function defineLocale<Category extends PluralCategory>() {
  return <Given extends Locale<Category>>(
    locale: Given & NoExtra<Given, Locale<Category>>,
  ): Locale<Category> => locale;
}
