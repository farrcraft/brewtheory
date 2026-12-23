import type { Locale } from "./commands";

/**
 * The device's locale, as the platform reports it. The core interprets it: which separators it supports, and which
 * region the language tag names.
 */
export function deviceLocale(): Locale {
  const decimal = new Intl.NumberFormat().formatToParts(1.1).find((part) => part.type === "decimal");
  return { decimalSeparator: decimal?.value ?? "", language: navigator.language };
}
