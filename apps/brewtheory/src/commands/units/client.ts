import type {
  ConversionInfoDto_Serialize,
  ConvertedQuantityDto_Serialize,
  ParsedQuantityDto,
  QuantityDto,
} from "../../bindings/commands";
import type { CommandResult } from "../result";

/** The value of an input field's text, as `parse_quantity` returns it. */
export type ParsedQuantity = ParsedQuantityDto;

// tauri-specta adds `_Serialize` to a type with an `Option` field, because the field would deserialize differently.
// The UI only ever receives these types, so it uses the plain names below.

/** A converted value, as `convert_quantity` returns it. */
export type ConvertedQuantity = ConvertedQuantityDto_Serialize;

/** What a conversion rests on, as `conversion_info` returns it. */
export type ConversionInfo = ConversionInfoDto_Serialize;

/**
 * The units commands. Kinds and units are the core's stable codes, such as `"volume_large"` and `"gal"`. These methods
 * never reject: failures come back as errors.
 */
export interface UnitsClient {
  /** Reads the raw text of an input field for a `kind` in `unit`. */
  parseQuantity(text: string, kind: string, unit: string): Promise<CommandResult<ParsedQuantity>>;
  /** Converts `value`, a `kind`, to the unit `to`. */
  convertQuantity(value: QuantityDto, kind: string, to: string): Promise<CommandResult<ConvertedQuantity>>;
  /** The source and validated range of a conversion, or `null` for an exact one. */
  conversionInfo(kind: string, from: string, to: string): Promise<CommandResult<ConversionInfo | null>>;
}
