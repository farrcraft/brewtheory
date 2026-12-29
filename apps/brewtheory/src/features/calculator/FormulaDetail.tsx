import type { ReactNode } from "react";
import type { Calculator, ResultModel } from "../../commands";
import { Sheet } from "../../components";
import { EXACT_CONVERSION_TEXT, NO_RANGE_TEXT, noteText, rangeText } from "../../messages";
import { useSheet } from "../../navigation";
import { detailSheet } from "./DetailButton";
import styles from "./FormulaDetail.module.css";
import { ResultMessages } from "./ResultMessages";
import type { ShownResult } from "./shown";

interface FormulaDetailProps {
  result: ShownResult;
  /** The calculator's inputs, whose labels name what a validated range is about. */
  inputs: Calculator["inputs"];
  /** The choice between models, if there is one. */
  children?: ReactNode;
}

/** A result's formula, its limits, and its source, in a sheet (SPEC-0002 R-13). */
export function FormulaDetail({ result, inputs, children }: FormulaDetailProps) {
  const { isOpen, close } = useSheet(detailSheet(result.id));
  const { label, model, shown } = result;
  return (
    <Sheet open={isOpen} onClose={close} title="How is this calculated?">
      <div className={styles.detail}>
        {/* The screen's own live region is silent behind a sheet, and a switch of the model changes this. */}
        <div className={styles.result} aria-live="polite" aria-atomic="true">
          <p className={styles.reading}>
            {label}: <strong>{shown.kind === "value" ? `${shown.number} ${shown.unit}` : shown.text}</strong>
          </p>
          <ResultMessages shown={shown} />
        </div>
        {model === null ? (
          <p className={styles.text}>{EXACT_CONVERSION_TEXT}</p>
        ) : (
          <ModelSections model={model} inputs={inputs} label={label} />
        )}
        {children}
      </div>
    </Sheet>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className={styles.section}>
      <h3>{title}</h3>
      {children}
    </section>
  );
}

interface ModelSectionsProps {
  model: ResultModel;
  inputs: Calculator["inputs"];
  /** The result's label. */
  label: string;
}

function ModelSections({ model, inputs, label }: ModelSectionsProps) {
  const notes = model.notes.map(noteText).filter((text) => text !== null);
  return (
    <>
      {model.formula !== null && (
        <Section title="Formula">
          <p className={styles.formula}>{model.formula}</p>
          <p className={styles.text}>where</p>
          <dl className={styles.variables}>
            {model.variables.map(({ symbol, meaning, unit }) => (
              <div className={styles.variable} key={symbol}>
                <dt>{symbol}</dt>
                <dd>
                  {meaning}, in {unit.label}
                </dd>
              </div>
            ))}
          </dl>
        </Section>
      )}
      <Section title="Model">
        <p className={styles.text}>{model.name}</p>
      </Section>
      <Section title="Source">
        <p className={styles.text}>{model.source}</p>
      </Section>
      <Section title="Valid for">
        {model.validated.length === 0 && <p className={styles.text}>{NO_RANGE_TEXT}</p>}
        {model.validated.map(({ input, range }) => (
          <p className={styles.text} key={input ?? ""}>
            {inputs.find(({ id }) => id === input)?.label ?? label}: {rangeText(range.minDisplay, range.maxDisplay)}
          </p>
        ))}
      </Section>
      {notes.length > 0 && (
        <Section title="Notes">
          {notes.map((text) => (
            <p className={styles.text} key={text}>
              {text}
            </p>
          ))}
        </Section>
      )}
    </>
  );
}
