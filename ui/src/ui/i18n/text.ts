import { pickLocale, translate as translateIn, type TextKey } from "./i18n";

const locale = pickLocale(navigator.languages);

/** A text of the interface in the language of the system. */
export function translate(key: TextKey, values: Record<string, string> = {}): string {
  return translateIn(locale, key, values);
}
