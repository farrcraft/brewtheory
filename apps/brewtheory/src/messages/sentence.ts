const LIST = new Intl.ListFormat("en", { type: "conjunction" });

/** Labels as part of a sentence: "Final Brix" becomes "final Brix". One that starts with an abbreviation, like "OG", stays. */
export function inSentence(labels: readonly string[]): string {
  return LIST.format(labels.map((label) => label.replace(/^\p{Lu}(?=\p{Ll})/u, (first) => first.toLowerCase())));
}
