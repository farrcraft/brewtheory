import type { ComponentProps } from "react";

export type BaseButtonProps = Omit<ComponentProps<"button">, "type">;

/**
 * The native button under every button of ours. It takes focus when pressed, because WebKit doesn't focus a button on
 * click, and a sheet returns focus to whatever had it when the sheet opened.
 */
export function BaseButton({ onClick, ...props }: BaseButtonProps) {
  return (
    <button
      {...props}
      type="button"
      onClick={(event) => {
        event.currentTarget.focus();
        onClick?.(event);
      }}
    />
  );
}
