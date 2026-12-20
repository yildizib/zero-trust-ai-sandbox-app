import en from "./locales/en.json";
import tr from "./locales/tr.json";

export const locales = { en, tr } as const;
export type Locale = keyof typeof locales;
export type TextKey = keyof typeof en;

/** The language of the system, Turkish or English (English when the system speaks neither). */
export function pickLocale(languages: readonly string[]): Locale {
  const first = languages[0]?.toLowerCase() ?? "";
  return first.startsWith("tr") ? "tr" : "en";
}

/** A text of the interface; `{name}` in the text is replaced by `values.name`. */
export function translate(
  locale: Locale,
  key: TextKey,
  values: Record<string, string> = {},
): string {
  return Object.entries(values).reduce(
    (text, [name, value]) => text.replaceAll(`{${name}}`, value),
    locales[locale][key],
  );
}
