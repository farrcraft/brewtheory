import { Component, type ReactNode } from "react";
import { Button, Message } from "./components";
import { ScreenHeader, useNavigation } from "./navigation";

function FailedScreen() {
  const { goBack } = useNavigation();
  return (
    <>
      <ScreenHeader title="This screen didn't open" />
      <Message kind="error">Something went wrong with this screen.</Message>
      <Button variant="primary" onClick={goBack}>
        Go back
      </Button>
    </>
  );
}

/** Shows a message and a way out when a screen fails to load or to render (ADR-0011 Decision 3). Key it by screen. */
export class ScreenBoundary extends Component<{ children: ReactNode }, { failed: boolean }> {
  override state = { failed: false };

  static getDerivedStateFromError() {
    return { failed: true };
  }

  override render() {
    return this.state.failed ? <FailedScreen /> : this.props.children;
  }
}
