import type {
  CalculatorDto_Serialize,
  CalculatorGroupDto_Serialize,
  EvaluationDto_Serialize,
  FieldDto_Serialize,
  FormDto_Deserialize,
  ModelDto_Serialize,
  QuantityDto,
  ResultDto_Serialize,
  ScaleDto_Serialize,
} from "../../bindings/commands";
import type { CommandResult } from "../result";

// The UI sends `_Deserialize` types and receives `_Serialize` ones (see `units/client.ts`), so it uses these plain names.

/** A group of the home screen, with its calculators. */
export type CalculatorGroup = CalculatorGroupDto_Serialize;

/** What a calculator is: its texts, inputs, results, and models. */
export type Calculator = CalculatorDto_Serialize;

/** The state of a calculator's form. What it leaves out is as it starts. */
export type CalculatorForm = FormDto_Deserialize;

/** Everything a calculator's screen shows. */
export type Evaluation = EvaluationDto_Serialize;

/** An input field, as evaluated. */
export type EvaluatedField = FieldDto_Serialize;

/** A result, as evaluated. */
export type EvaluatedResult = ResultDto_Serialize;

/** The model a result uses, with its formula detail. */
export type ResultModel = ModelDto_Serialize;

/** A result's scale. */
export type ResultScale = ScaleDto_Serialize;

/**
 * A calculator's saved inputs, by input id: the `quantity` of its field in the last answer, or `null` for a field without
 * one, which is restored empty. Leave out an input the brewer hasn't touched, so that it starts at its default.
 */
export type SavedInputs = Record<string, QuantityDto | null>;

/** The calculators commands. These methods never reject: failures come back as errors. */
export interface CalculatorsClient {
  /** Every calculator, by group, in the order of the home screen. */
  listCalculators(): Promise<CommandResult<CalculatorGroup[]>>;
  /**
   * Evaluates a whole form. What the brewer typed is never an error of the call: each field and result has its own
   * state. Load the preferences and the calculators first.
   */
  evaluateCalculator(calculator: string, form: CalculatorForm): Promise<CommandResult<Evaluation>>;
  /** Loads what is kept between runs of the app, and returns the inputs of each calculator that has any. */
  loadCalculators(): Promise<CommandResult<Record<string, SavedInputs>>>;
  /** Replaces the saved inputs of a calculator. */
  saveCalculatorInputs(calculator: string, inputs: SavedInputs): Promise<CommandResult<null>>;
  /** Makes a `model` the brewer's default for a result. Evaluate again to see it. */
  setDefaultModel(calculator: string, output: string, model: string): Promise<CommandResult<null>>;
  /** Returns a result to its recommended model. Evaluate again to see it. */
  resetDefaultModel(calculator: string, output: string): Promise<CommandResult<null>>;
}
