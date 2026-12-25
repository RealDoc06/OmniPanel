// "Permissions" section (macOS): each privacy permission OmniPanel uses, whether it is
// allowed, and the button that asks for it or opens its page in System Settings.
import type { AudioPermission, Permission, PermissionStatus } from "@omni/protocol";
import { useState } from "react";
import { I } from "../../components/Icon";
import { Button, Field, Section } from "../../components/ui";
import { api } from "../../lib/backend";
import { usePolling } from "../../lib/hooks";
import { run } from "../../lib/store";
import { toastError } from "../../lib/toast";

/** `pane` is its page under System Settings, Privacy & Security. */
const PERMISSIONS: Record<Permission, { label: string; use: string; pane: string }> = {
  systemAudio: { label: "System audio recording", use: "App volumes, a speaker per app, sharing app sound.", pane: "Privacy_ScreenCapture" },
  microphone: { label: "Microphone", use: "Voice changer.", pane: "Privacy_Microphone" },
  accessibility: { label: "Accessibility", use: "Buttons that press keys or type text.", pane: "Privacy_Accessibility" },
  automation: { label: "Automation", use: "AppleScript buttons. macOS asks once for each app a script controls.", pane: "Privacy_Automation" },
  localNetwork: { label: "Local network", use: "OBS, Home Assistant and web requests on other computers of your network.", pane: "Privacy_LocalNetwork" },
};

export function PermissionSettings() {
  const [permissions, setPermissions] = useState<PermissionStatus[]>([]);
  /** The one whose system prompt is up. */
  const [asking, setAsking] = useState<Permission | null>(null);
  // Follows changes made in System Settings.
  usePolling(async () => setPermissions(await api.getPermissions()), 2000, asking === null);

  const allow = async (permission: Permission) => {
    setAsking(permission);
    try {
      setPermissions(await api.requestPermission(permission));
    } catch (e) {
      toastError(e);
    } finally {
      setAsking(null);
    }
  };
  const openPane = (pane: string) => void run(api.runAction({ type: "open", target: `x-apple.systempreferences:com.apple.preference.security?${pane}` }));

  return (
    <Section title="Permissions" id="settings-permissions">
      {permissions.map(({ permission, state }) => {
        const { label, use, pane } = PERMISSIONS[permission];
        return (
          <Field key={permission} label={label} hint={use}>
            <div className="flex items-center gap-3">
              <State state={state} />
              {state === "undetermined" ? (
                <Button size="sm" variant="primary" disabled={asking !== null} onClick={() => void allow(permission)}>
                  {asking === permission ? "Answer the macOS prompt" : "Allow"}
                </Button>
              ) : (
                state !== "granted" && (
                  <Button size="sm" icon="external-link" onClick={() => openPane(pane)}>
                    Open System Settings
                  </Button>
                )
              )}
            </div>
          </Field>
        );
      })}
    </Section>
  );
}

function State({ state }: { state: AudioPermission | null }) {
  switch (state) {
    case "granted":
      return (
        <span className="flex w-36 items-center gap-1.5 text-success">
          <I name="circle-check" className="size-4" /> Allowed
        </span>
      );
    case "denied":
    case "undetermined":
      return (
        <span className="flex w-36 items-center gap-1.5 text-warning">
          <I name="triangle-alert" className="size-4" /> Not allowed
        </span>
      );
    case null:
      return <span className="w-36 text-muted">Asked on first use</span>;
  }
}
