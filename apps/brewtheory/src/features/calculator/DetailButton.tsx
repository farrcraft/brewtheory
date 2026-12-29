import { Button, MoreIcon } from "../../components";
import { useSheet } from "../../navigation";
import styles from "./DetailButton.module.css";

/** The name of the sheet with a result's formula detail. */
export const detailSheet = (result: string) => `formula:${result}`;

interface DetailButtonProps {
  /** The result's id. */
  result: string;
  label: string;
  onPlate?: boolean;
}

/** Opens a result's formula detail (SPEC-0002 R-13). On the plate, it is only an icon while the screen area is low. */
export function DetailButton({ result, label, onPlate = false }: DetailButtonProps) {
  const { open } = useSheet(detailSheet(result));
  return (
    <Button
      variant={onPlate ? "plate" : "secondary"}
      label={`How is this calculated? ${label}`}
      opensSheet
      onClick={open}
    >
      <span className={styles.words}>How is this calculated?</span>
      {onPlate && (
        <span className={styles.icon}>
          <MoreIcon />
        </span>
      )}
    </Button>
  );
}
