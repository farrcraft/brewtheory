import { useRef, useState } from "react";
import { useCommands, type CommandResult, type ErrorDto } from "../../commands";
import { Button, Message, RadioRows } from "../../components";
import { commandErrorText, modelStatusText } from "../../messages";
import styles from "./FormulaDetail.module.css";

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
  const [error, setError] = useState<ErrorDto | null>(null);
  const status = useRef<HTMLParagraphElement>(null);

  const nameOf = (id: string | null) => models.find((model) => model.id === id)?.name ?? null;
  const recommended = models[0]?.id;
  if (recommended === undefined || models.length < 2) return null;

  const choose = (model: string) => {
    setError(null);
    onChoose(model);
  };
  const changeDefault = async (command: Promise<CommandResult<null>>) => {
    const answer = await command;
    if (answer.status === "error") {
      setError(answer.error);
      return;
    }
    setError(null);
    // The button that was pressed goes away, and focus would go with it.
    status.current?.focus();
    onDefaultChange();
  };

  return (
    <div className={styles.choice}>
      <RadioRows
        legend="Choose a model"
        options={models.map(({ id, name }) => ({ id, label: name }))}
        value={chosen}
        onChange={choose}
      />
      <p className={styles.text} ref={status} tabIndex={-1} role="status">
        {modelStatusText(nameOf(chosen) ?? "", chosen === recommended, nameOf(brewersDefault))}
      </p>
      {error !== null && <Message kind="error">{commandErrorText(error)}</Message>}
      {chosen !== recommended && chosen !== brewersDefault && (
        <Button
          key="use"
          onClick={() => {
            void changeDefault(calculators.setDefaultModel(calculator, result, chosen));
          }}
        >
          Use this model by default
        </Button>
      )}
      {brewersDefault !== null && brewersDefault !== recommended && (
        <Button
          key="reset"
          onClick={() => {
            // Also for the current calculation, whatever was chosen for it.
            choose(recommended);
            void changeDefault(calculators.resetDefaultModel(calculator, result));
          }}
        >
          Reset to recommended model
        </Button>
      )}
    </div>
  );
}
