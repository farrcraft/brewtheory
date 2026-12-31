import { useCommands, type CommandResult } from "../../commands";
import { Choice } from "../../components";
import { modelStatusText } from "../../messages";

interface ModelChoiceProps {
  calculator: string;
  /** The result's id. */
  result: string;
  /** The models to choose from, the recommended one first, as the core lists them. */
  models: readonly { id: string; name: string }[];
  /** The id of the model in use. */
  chosen: string;
  /** The id of the brewer's default model, if they have one. */
  brewersDefault: string | null;
  onChoose: (model: string) => void;
  /** The brewer's default has changed, so the result has to be evaluated again. */
  onDefaultChange: () => void;
}

/** Switches a result's model, for now or by default (SPEC-0002 R-19). A result with one model has no choice (R-17). */
export function ModelChoice(props: ModelChoiceProps) {
  const { calculator, result, models, chosen, brewersDefault, onChoose, onDefaultChange } = props;
  const { calculators } = useCommands();

  const nameOf = (id: string | null) => models.find((model) => model.id === id)?.name ?? null;
  const recommended = models[0]?.id;
  if (recommended === undefined || models.length < 2) return null;

  const changeDefault = async (command: Promise<CommandResult<null>>) => {
    const answer = await command;
    if (answer.status === "error") return answer.error;
    onDefaultChange();
    return null;
  };
  const use = {
    label: "Use this model by default",
    run: () => changeDefault(calculators.setDefaultModel(calculator, result, chosen)),
  };
  const reset = {
    label: "Reset to recommended model",
    run: () => {
      // Also for the current calculation, whatever was chosen for it.
      onChoose(recommended);
      return changeDefault(calculators.resetDefaultModel(calculator, result));
    },
  };

  return (
    <Choice
      legend="Choose a model"
      options={models.map(({ id, name }) => ({ id, label: name }))}
      value={chosen}
      onChoose={(model) => {
        onChoose(model);
        return Promise.resolve(null);
      }}
      status={modelStatusText(nameOf(chosen) ?? "", chosen === recommended, nameOf(brewersDefault))}
      actions={[
        ...(chosen !== recommended && chosen !== brewersDefault ? [use] : []),
        ...(brewersDefault !== null && brewersDefault !== recommended ? [reset] : []),
      ]}
    />
  );
}
