import { NavRow, Sheet } from "../../components";
import { useSheet } from "../../navigation";
import styles from "./AboutScreen.module.css";

interface LicenseRowProps {
  software: { name: string; version?: string; license: string; source: string };
  /** The full text of each license and notice. */
  texts: readonly string[];
}

/** One piece of third-party software, which opens a sheet with its license. */
export function LicenseRow({ software: { name, version, license, source }, texts }: LicenseRowProps) {
  const title = version === undefined ? name : `${name} ${version}`;
  const { isOpen, open, close } = useSheet(`license:${title}`);
  return (
    <li>
      <NavRow name={title} description={license} opensSheet onClick={open} />
      <Sheet open={isOpen} onClose={close} title={title}>
        <div className={styles.license}>
          <p>License: {license}</p>
          <p>Source: {source}</p>
          {texts.map((text) => (
            <p className={styles.text} key={text}>
              {text}
            </p>
          ))}
        </div>
      </Sheet>
    </li>
  );
}
