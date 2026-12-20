import { describe, expect, it } from "vitest";

import { locales, pickLocale, translate } from "./i18n";

const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

describe("the Turkish and English texts", () => {
  it("E01-C28 every text key exists in both files", () => {
    const english = Object.keys(locales.en).sort();
    const turkish = Object.keys(locales.tr).sort();
    expect(turkish).toEqual(english);
  });

  it("E01-C28 a text has the same placeholders in both files", () => {
    for (const key of Object.keys(locales.en) as (keyof typeof locales.en)[]) {
      expect(placeholders(locales.tr[key]), key).toEqual(placeholders(locales.en[key]));
    }
  });

  it("E01-C28 no text is empty", () => {
    for (const texts of Object.values(locales)) {
      for (const [key, text] of Object.entries(texts)) {
        expect(text.trim(), key).not.toBe("");
      }
    }
  });
});

describe("the language and the texts", () => {
  it("picks Turkish for a Turkish system and English otherwise", () => {
    expect(pickLocale(["tr-TR", "en-US"])).toBe("tr");
    expect(pickLocale(["en-GB"])).toBe("en");
    expect(pickLocale(["de-DE"])).toBe("en");
    expect(pickLocale([])).toBe("en");
  });

  it("fills in a value", () => {
    expect(translate("en", "app.version", { version: "1.2.3" })).toBe("Version 1.2.3");
    expect(translate("tr", "app.version", { version: "1.2.3" })).toBe("Sürüm 1.2.3");
  });
});
