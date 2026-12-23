//! Conversion factors: to SI base units (SPEC-0001 § Linear conversions), and between the color
//! and carbonation scales that convert by a fixed factor. SI prefixes (milli-, kilo-) and the
//! minute, hour, and day are applied inline: they are exact by the SI's own definitions (BIPM,
//! *The International System of Units*, 9th edition, 2019, Tables 7 and 8).

/// One litre in cubic metres.
///
/// # Source
/// BIPM, *The International System of Units*, 9th edition (2019), Table 8: 1 L = 1 dm³.
///
/// # Validity
/// Exact by definition.
pub const LITER_M3: f64 = 1.0e-3;

/// One US gallon in cubic metres: 231 in³ with the international inch (0.0254 m).
///
/// # Source
/// NIST Special Publication 811 (2008), Appendix B.8, "gallon [U.S.]"; the 1959 international
/// yard and pound agreement (SPEC-0001 § Linear conversions).
///
/// # Validity
/// Exact by definition.
pub const US_GALLON_M3: f64 = 3.785_411_784e-3;

/// One US fluid ounce in cubic metres: 1/128 US gallon.
///
/// # Source
/// NIST Special Publication 811 (2008), Appendix B.8, "ounce [U.S. fluid]".
///
/// # Validity
/// Exact by definition.
pub const US_FLUID_OUNCE_M3: f64 = US_GALLON_M3 / 128.0;

/// One avoirdupois pound in kilograms.
///
/// # Source
/// The 1959 international yard and pound agreement; NIST Special Publication 811 (2008),
/// Appendix B.8, "pound (avoirdupois)".
///
/// # Validity
/// Exact by definition.
pub const POUND_KG: f64 = 0.453_592_37;

/// One avoirdupois ounce in kilograms: 1/16 pound.
///
/// # Source
/// NIST Special Publication 811 (2008), Appendix B.8, "ounce (avoirdupois)".
///
/// # Validity
/// Exact by definition.
pub const OUNCE_KG: f64 = POUND_KG / 16.0;

/// One bar in pascals.
///
/// # Source
/// NIST Special Publication 811 (2008), Appendix B.8, "bar": 1 bar = 100 kPa.
///
/// # Validity
/// Exact by definition.
pub const BAR_PA: f64 = 1.0e5;

/// One pound-force per square inch in pascals: 0.45359237 kg × 9.80665 m/s² ÷ (0.0254 m)².
///
/// # Source
/// Derived from the exact pound, standard gravity (9.80665 m/s², 3rd CGPM, 1901), and the
/// international inch. NIST Special Publication 811 (2008), Appendix B.8 lists 6.894757 E+03,
/// rounded.
///
/// # Validity
/// Exact by definition (to `f64` precision).
pub const PSI_PA: f64 = POUND_KG * 9.806_65 / (0.0254 * 0.0254);

/// EBC per SRM: 25 / 12.7 (≈ 1.9685). Both scales are absorbance at 430 nm: SRM is 10 × A₄₃₀
/// in a ½-inch (12.7 mm) cell, so 12.7 × A₄₃₀ per cm, and EBC is 25 × A₄₃₀ per cm.
///
/// # Source
/// ASBC Methods of Analysis, Beer-10 "Color", Part A [SPEC-0001 S5]; Analytica-EBC method 9.6
/// and MEBAK B-400.03.110 [SPEC-0001 S6]. The unrounded factor is the owner's choice
/// (SPEC-0001 Q7); brewing references often round it to 1.97, 0.08 % higher.
///
/// # Validity
/// Exact by the two method definitions, for any color of 0 SRM or more.
pub const EBC_PER_SRM: f64 = 25.0 / 12.7;

/// Grams of CO₂ per litre in one volume of CO₂: the density of CO₂ at 0 °C and 101.325 kPa,
/// the reference conditions of a "volume" [SPEC-0001 S8].
///
/// # Source
/// NIST Chemistry WebBook, SRD 69, carbon dioxide at 273.15 K and 1 atm: 1.9768 kg/m³, from the
/// Span & Wagner equation of state [SPEC-0001 S9]. The real-gas value is the owner's choice
/// (SPEC-0001 Q9); many guides use the ideal-gas 1.96, 0.9 % lower.
///
/// # Validity
/// A measured constant with an uncertainty of 0.03–0.05 %, for any carbonation of 0 vol or
/// more. It converts by a fixed factor, so a round trip is exact to `f64` precision.
pub const CO2_GRAMS_PER_LITER_PER_VOLUME: f64 = 1.9768;
