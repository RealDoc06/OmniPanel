// The panel under the macOS menu bar icon, in a window of its own (src-tauri/src/panel.rs):
// speakers or microphones, apps, the voice changer and buttons picked from the layouts.
// Settings, Menu bar (`settings.menuBar`) chooses what is here. Escape closes it.
import type { AppAudio, AudioDirection, DeviceKind, DeviceLevel, MenuBarState, VolumeState, VolumeTarget } from "@omni/protocol";
import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { DeckControlView } from "../components/DeckControl";
import { DeviceSelect } from "../components/DeviceSelect";
import { I } from "../components/Icon";
import { Toasts } from "../components/Overlays";
import { Button, IconButton, Notice, Select, Switch } from "../components/ui";
import { describeAction, recordsOnly } from "../lib/actions";
import { api, shell } from "../lib/backend";
import { usePolling, useResource, useThrottled } from "../lib/hooks";
import type { IconName } from "../lib/icons";
import { patchSection, quitFromPanel, run, useAppTheme, useProfiles, useRuntime, useSettings, useVoicePresets } from "../lib/store";
import { applyTheme } from "../lib/theme";
import { toast, toastError } from "../lib/toast";
import { useUpdateVersion } from "../lib/updates";
import { cx, errorMessage } from "../lib/util";

const DEVICE_ICONS: Record<AudioDirection, Record<DeviceKind, IconName>> = {
  output: { builtIn: "speaker", bluetooth: "headphones", display: "monitor", virtual: "audio-lines", other: "volume-2" },
  input: { builtIn: "mic", bluetooth: "headphones", display: "monitor", virtual: "audio-lines", other: "mic" },
};

/** Icon, name, mute, slider, percentage, and for apps the speaker select. Sliders start at the same place. */
const DEVICE_COLUMNS = "grid-cols-[minmax(0,1fr)_1.75rem_8.5rem_2.25rem]";
const APP_COLUMNS = "grid-cols-[minmax(0,1fr)_1.75rem_6.5rem_2.25rem_1.5rem]";

export function Panel() {
  const theme = useAppTheme();
  useLayoutEffect(() => applyTheme(theme), [theme]);
  const { menuBar } = useSettings();
  const update = useUpdateVersion();
  const [state, setState] = useState<MenuBarState | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [direction, setDirection] = useState<AudioDirection>("output");
  /** Local changes win over polls for a moment, and over one sent before them. */
  const touchedAt = useRef(0);
  const touch = (recipe: (state: MenuBarState) => MenuBarState) => {
    touchedAt.current = Date.now();
    setState((s) => s && recipe(s));
  };

  const load = async () => {
    const asked = Date.now();
    try {
      const next = await api.getMenuBar();
      if (asked > touchedAt.current + 1000) setState(next);
      setError(null);
    } catch (e) {
      setError(errorMessage(e));
    }
  };
  // The window is hidden until it is measured, and polling waits for a visible one.
  useEffect(() => void load(), []);
  usePolling(load, 1500);

  const content = useRef<HTMLDivElement>(null);
  const ready = state !== null || error !== null;
  useLayoutEffect(() => {
    const el = content.current;
    if (!ready || !el) return;
    // The frame's border is outside of the content.
    const fit = () => void shell.fitPanel(Math.ceil(el.getBoundingClientRect().height) + 2).catch(toastError);
    fit();
    const observer = new ResizeObserver(fit);
    observer.observe(el);
    return () => observer.disconnect();
  }, [ready]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && void shell.closePanel();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const directions: AudioDirection[] = [...(menuBar.speakers ? ["output" as const] : []), ...(menuBar.microphones ? ["input" as const] : [])];
  const shown = directions.includes(direction) ? direction : directions[0];
  const nothing = directions.length === 0 && !menuBar.apps && !menuBar.voice && menuBar.buttons.length === 0;

  return (
    <div className="h-full overflow-y-auto rounded-[12px] border border-line bg-bg">
      <div ref={content}>
        <header className="flex h-11 items-center gap-1 pr-2 pl-3">
          {directions.map((d) => (
            <IconButton
              key={d}
              icon={d === "output" ? "volume-2" : "mic"}
              label={d === "output" ? "Speakers" : "Microphones"}
              active={d === shown}
              onClick={() => setDirection(d)}
            />
          ))}
          <span className="ml-auto" />
          {update && (
            <Button size="sm" variant="ghost" className="text-accent" onClick={() => void run(shell.showMain("settings-updates"))}>
              Update available
            </Button>
          )}
          <IconButton icon="settings" label="Choose what to show" onClick={() => void run(shell.showMain("settings-menuBar"))} />
        </header>
        {error && (
          <div className="px-3 pb-2">
            <Notice tone="error">{error}</Notice>
          </div>
        )}
        {state && (
          <>
            {shown && <Devices direction={shown} state={state} touch={touch} />}
            {menuBar.apps && <Apps state={state} touch={touch} />}
            {menuBar.voice && <Voice />}
            <Buttons state={state} onPressed={load} />
          </>
        )}
        {nothing && <p className="px-3 pb-3 text-muted">Everything is hidden. Choose what to show in Settings.</p>}
        <footer className="flex h-10 items-center justify-between border-t border-line px-1.5">
          <Button size="sm" variant="ghost" onClick={() => void run(shell.showMain())}>
            Open OmniPanel
          </Button>
          <Button size="sm" variant="ghost" onClick={() => void run(quitFromPanel())}>
            Quit <span className="text-muted">⌘Q</span>
          </Button>
        </footer>
      </div>
      <Toasts />
    </div>
  );
}

type Touch = (recipe: (state: MenuBarState) => MenuBarState) => void;

function Devices({ direction, state, touch }: { direction: AudioDirection; state: MenuBarState; touch: Touch }) {
  const { menuBar } = useSettings();
  const key = direction === "output" ? "speakers" : "microphones";
  const hidden = direction === "output" ? menuBar.hiddenSpeakers : menuBar.hiddenMicrophones;
  const devices = state[key].filter((d) => !hidden.includes(d.id));
  const patch = (change: (device: DeviceLevel) => DeviceLevel) => touch((s) => ({ ...s, [key]: s[key].map(change) }));
  const sendVolume = useThrottled(
    // The direction goes along: it can change before a delayed call.
    (to: AudioDirection, id: string, value: number) => void api.setDeviceVolume(to, id, value).catch(toastError),
    50,
  );

  const select = (id: string) => {
    patch((d) => ({ ...d, isDefault: d.id === id }));
    api.setDefaultDevice(direction, id).catch(toastError);
  };

  return (
    <div role="radiogroup" aria-label={direction === "output" ? "Speakers" : "Microphones"} className="px-3 pb-2">
      {devices.length === 0 && <p className="py-1.5 text-muted">{direction === "output" ? "No speakers to show." : "No microphones to show."}</p>}
      {devices.map((d) => (
        <LevelRow
          key={d.id}
          name={d.name}
          columns={DEVICE_COLUMNS}
          level={d.level}
          mic={direction === "input"}
          onVolume={(volume) => {
            patch((other) => (other.id === d.id && other.level ? { ...other, level: { ...other.level, volume } } : other));
            sendVolume(direction, d.id, volume);
          }}
          onMute={(muted) => {
            patch((other) => (other.id === d.id && other.level ? { ...other, level: { ...other.level, muted } } : other));
            api.setDeviceMuted(direction, d.id, muted).catch(toastError);
          }}
        >
          <button
            type="button"
            role="radio"
            aria-checked={d.isDefault}
            title={d.isDefault ? d.name : `Use ${d.name}`}
            onClick={() => select(d.id)}
            className="group flex h-full min-w-0 items-center gap-2.5 text-left"
          >
            <span
              className={cx(
                "flex size-7 shrink-0 items-center justify-center rounded-full",
                d.isDefault ? "bg-accent text-on-accent" : "bg-hover text-muted group-hover:text-fg",
              )}
            >
              <I name={DEVICE_ICONS[direction][d.kind]} className="size-4" />
            </span>
            <span className="truncate">{d.name}</span>
          </button>
        </LevelRow>
      ))}
    </div>
  );
}

function Apps({ state, touch }: { state: MenuBarState; touch: Touch }) {
  const { menuBar } = useSettings();
  const { mixer } = state;
  const { capabilities } = mixer;
  const apps = mixer.apps.filter((a) => !recordsOnly(a) && !menuBar.hiddenApps.includes(a.id));
  const patch = (id: string, change: Partial<AppAudio>) =>
    touch((s) => ({ ...s, mixer: { ...s.mixer, apps: s.mixer.apps.map((a) => (a.id === id ? { ...a, ...change } : a)) } }));
  const sendVolume = useThrottled((target: VolumeTarget, value: number) => void api.setVolume(target, value).catch(toastError), 50);

  return (
    <div className="border-t border-line px-3 py-2">
      {capabilities.permission && capabilities.permission !== "granted" && (
        <div className="flex items-center gap-2 py-1">
          <Notice tone="warn">App volumes need a permission.</Notice>
          <Button size="sm" onClick={() => void run(shell.showMain("settings-permissions"))}>
            Permissions
          </Button>
        </div>
      )}
      {apps.length === 0 && <p className="py-1.5 text-muted">Apps show up here while they play sound.</p>}
      {apps.map((app) => (
        <LevelRow
          key={app.id}
          name={app.name}
          columns={APP_COLUMNS}
          level={app}
          disabled={!capabilities.perAppVolume}
          onVolume={(volume) => {
            patch(app.id, { volume });
            sendVolume({ type: "app", app: app.id }, volume);
          }}
          onMute={(muted) => {
            patch(app.id, { muted });
            api.setMuted({ type: "app", app: app.id }, muted).catch(toastError);
          }}
          end={
            capabilities.perAppOutput &&
            app.output && (
              // The select covers its icon: the native menu opens in place.
              <span
                title={`${app.name} plays on`}
                className={cx(
                  "relative flex size-6 items-center justify-center rounded-ui-sm focus-within:bg-hover hover:bg-hover",
                  app.output.type === "default" ? "text-muted" : "text-accent",
                )}
              >
                <I name="speaker" className="size-3.5" />
                <DeviceSelect
                  ariaLabel={`${app.name} plays on`}
                  className="absolute inset-0 h-full opacity-0"
                  devices={mixer.devices.outputs}
                  value={app.output}
                  onChange={(device) => {
                    patch(app.id, { output: device === null ? { type: "default" } : { type: "device", id: device } });
                    api.runAction({ type: "appDevice", app: app.id, direction: "output", device }).catch(toastError);
                  }}
                />
              </span>
            )
          }
        >
          <span className="flex min-w-0 items-center gap-2.5">
            <AppIcon app={app.id} />
            <span className="truncate" title={app.name}>
              {app.name}
            </span>
            {app.playing && (
              <span role="img" aria-label="Playing" title="Playing" className="-ml-1 shrink-0 text-success">
                <I name="activity" className="size-3" />
              </span>
            )}
          </span>
        </LevelRow>
      ))}
    </div>
  );
}

const icons = new Map<string, Promise<string | null>>();

function AppIcon({ app }: { app: string }) {
  const icon = useResource(() => {
    const known = icons.get(app) ?? api.appIcon(app);
    icons.set(app, known);
    return known;
  }, [app]);
  return (
    <span className="flex size-7 shrink-0 items-center justify-center text-muted">
      {icon.data ? <img src={icon.data} alt="" draggable={false} className="size-6" /> : <I name="app-window" className="size-4" />}
    </span>
  );
}

/** One line: what it is (`children`), mute, slider, percentage, and an optional `end` cell. */
function LevelRow({
  name,
  columns,
  level,
  mic = false,
  disabled = false,
  onVolume,
  onMute,
  children,
  end,
}: {
  name: string;
  columns: string;
  /** `null`: it has no volume to change. */
  level: VolumeState | null;
  mic?: boolean;
  disabled?: boolean;
  onVolume: (volume: number) => void;
  onMute: (muted: boolean) => void;
  children: ReactNode;
  end?: ReactNode;
}) {
  const muted = level?.muted ?? false;
  return (
    <div className={cx("grid h-9 items-center gap-x-2", columns)}>
      {children}
      {level ? (
        <>
          <IconButton
            icon={mic ? (muted ? "mic-off" : "mic") : muted ? "volume-x" : "volume-2"}
            label={`${muted ? "Unmute" : "Mute"} ${name}`}
            tone={muted ? "danger" : "default"}
            disabled={disabled}
            onClick={() => onMute(!muted)}
          />
          <input
            type="range"
            aria-label={`${name} volume`}
            min={0}
            max={1}
            step={0.01}
            value={level.volume}
            disabled={disabled}
            onChange={(e) => onVolume(Number(e.target.value))}
            style={{ "--fill": `${level.volume * 100}%` }}
            className={cx("w-full min-w-0", (muted || disabled) && "opacity-40")}
          />
          <span className="text-right text-xs text-muted tabular-nums">{Math.round(level.volume * 100)}%</span>
        </>
      ) : (
        <span className="col-span-3 text-right text-xs text-muted">No volume control</span>
      )}
      {end}
    </div>
  );
}

function Voice() {
  const { voice } = useSettings();
  const presets = useVoicePresets();
  const { error } = useRuntime().voice;
  return (
    <div className="border-t border-line px-3 py-2">
      <div className="flex h-9 items-center gap-2.5">
        <span className="flex size-7 shrink-0 items-center justify-center text-muted">
          <I name="audio-waveform" className="size-4" />
        </span>
        <span className="flex-1">Voice changer</span>
        <Select
          ariaLabel="Voice"
          className="w-36"
          value={voice.presetId}
          options={presets.map((p) => ({ value: p.id, label: p.name }))}
          onChange={(presetId) => patchSection("voice", { presetId })}
        />
        <Switch label="Voice changer" checked={voice.enabled} onChange={(enabled) => patchSection("voice", { enabled })} />
      </div>
      {voice.enabled && error && <Notice tone="error">{error}</Notice>}
    </div>
  );
}

function Buttons({ state, onPressed }: { state: MenuBarState; onPressed: () => Promise<void> }) {
  const controls = useProfiles().flatMap((p) => p.pages.flatMap((page) => page.controls));
  // The chosen ones that still exist and do something, in their order.
  const buttons = useSettings().menuBar.buttons.flatMap(
    (id) => controls.find((c) => c.id === id && c.kind.type === "button" && c.kind.action) ?? [],
  );
  if (buttons.length === 0) return null;

  const press = async (id: string) => {
    try {
      const { message } = await api.pressButton(id);
      if (message) toast(message);
    } catch (e) {
      toastError(e);
    }
    await onPressed();
  };

  return (
    <div className="grid grid-cols-5 gap-2 border-t border-line p-3">
      {buttons.map((control) => {
        const live = state.buttons.find((b) => b.id === control.id);
        const name = control.style.label || (control.kind.type === "button" ? describeAction(control.kind.action) : "");
        return (
          <button
            key={control.id}
            type="button"
            title={name}
            aria-label={name}
            aria-pressed={live?.active}
            disabled={live?.disabled}
            onClick={() => void press(control.id)}
            className={cx("aspect-square rounded-ui enabled:hover:brightness-125 enabled:active:brightness-75", live?.disabled && "opacity-40")}
          >
            <DeckControlView control={control} active={live?.active} truncateLabel />
          </button>
        );
      })}
    </div>
  );
}
