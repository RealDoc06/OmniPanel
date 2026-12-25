import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import { ErrorBoundary, ErrorScreen } from "./components/ErrorBoundary";

const root = createRoot(document.getElementById("root") ?? document.body);

/** `?panel` is the menu bar panel's own window (src-tauri/src/panel.rs). */
const panel = new URLSearchParams(location.search).has("panel");
document.documentElement.toggleAttribute("data-panel", panel);

// Both load the host state (the store) before their first render.
const load = panel ? import("./panel/Panel").then((m) => m.Panel) : import("./App").then((m) => m.App);
load.then(
  (Root) =>
    root.render(
      <StrictMode>
        <ErrorBoundary>
          <Root />
        </ErrorBoundary>
      </StrictMode>,
    ),
  (error: unknown) => {
    root.render(<ErrorScreen title="OmniPanel couldn't start" error={error} />);
    // The panel stays hidden until its content is measured, which won't happen now.
    if (panel) void import("./lib/backend").then(({ shell }) => shell.fitPanel(320));
  },
);
