import { BaseButton } from "./BaseButton";
import { ChevronDownIcon } from "./icons";
import styles from "./UnitButton.module.css";

interface UnitButtonProps {
  /** The unit's label, such as "°P". */
  unit: string;
  /** The label of the field or result that the unit belongs to. */
  of: string;
  /** Whether it is on the plate, whose cobalt needs other colors. */
  onPlate?: boolean;
  onClick: () => void;
}

/** Shows a unit and opens the sheet that switches it. */
export function UnitButton({ unit, of, onPlate = false, onClick }: UnitButtonProps) {
  return (
    <BaseButton
      className={styles.unitButton}
      data-on-plate={onPlate || undefined}
      aria-label={`${unit}, unit of ${of}`}
      aria-haspopup="dialog"
      onClick={onClick}
    >
      {unit}
      <ChevronDownIcon />
    </BaseButton>
  );
}
