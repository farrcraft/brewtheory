/** The notes in a unit conversion's formula detail. Their content is from SPEC-0001's domain rules. */
const NOTES: Record<string, string> = {
  "conversion.apparent_extract_below_1000":
    "A finished beer or wine can be lighter than water. Its °P or °Bx is then below zero, and is called apparent extract.",
  "conversion.brix_equals_plato":
    "°Bx and °P are treated as equal. They differ by less than brewing instruments can show.",
  "conversion.brix_not_refractometer":
    "This is Brix by density, as a hydrometer reads it. A refractometer reading needs a correction first.",
  "conversion.co2_factor_often_1_96":
    "Many guides use 1.96 g/L per volume, which treats CO₂ as an ideal gas. BrewTheory uses its measured density, 1.9768 g/L.",
  "conversion.ebc_factor_often_1_97":
    "Many references round this factor to 1.97. BrewTheory uses 25 ÷ 12.7, which follows from how the two scales are defined.",
  "conversion.lovibond_is_a_malt_scale": "°L is a scale for malt. For the color of a beer, it is an approximation.",
  "conversion.lovibond_primary_source_unknown":
    "Brewing software commonly uses this formula, but its original source is unknown.",
  "conversion.lovibond_worse_for_dark_colors": "It fits pale colors best, and gets worse as colors get darker.",
};

/** The text of a note, or `null` for an unknown code: without its text, a note has nothing to say. */
export function noteText(code: string): string | null {
  return NOTES[code] ?? null;
}
