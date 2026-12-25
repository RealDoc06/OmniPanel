// "Menu bar" section (macOS): what the panel under the menu bar icon shows (src/panel/Panel.tsx).
import type { MenuBarSettings as Config } from "@omni/protocol";
import { Field, IconButton, Section, Select, Switch } from "../../components/ui";
import { describeAction, recordsOnly } from "../../lib/actions";
import { api } from "../../lib/backend";
import { useResource } from "../../lib/hooks";
import { patchSection, useProfiles, useSettings } from "../../lib/store";
import { moveItem } from "../../lib/util";

const patch = (change: Partial<Config>) => patchSection("menuBar", change);

export function MenuBarSettings() {
  const { menuBar } = useSettings();
  const state = useResource(() => api.getMenuBar()).data;
  return (
    <Section title="Menu bar" id="settings-menuBar">
      <Field label="Speakers">
        <div className="flex h-7 items-center">
          <Switch label="Speakers" checked={menuBar.speakers} onChange={(speakers) => patch({ speakers })} />
        </div>
        {menuBar.speakers && (
          <Shown items={state?.speakers} hidden={menuBar.hiddenSpeakers} onChange={(hiddenSpeakers) => patch({ hiddenSpeakers })} />
        )}
      </Field>
      <Field label="Microphones">
        <div className="flex h-7 items-center">
          <Switch label="Microphones" checked={menuBar.microphones} onChange={(microphones) => patch({ microphones })} />
        </div>
        {menuBar.microphones && (
          <Shown items={state?.microphones} hidden={menuBar.hiddenMicrophones} onChange={(hiddenMicrophones) => patch({ hiddenMicrophones })} />
        )}
      </Field>
      <Field label="Apps">
        <div className="flex h-7 items-center">
          <Switch label="Apps" checked={menuBar.apps} onChange={(apps) => patch({ apps })} />
        </div>
        {menuBar.apps && (
          <Shown items={state?.mixer.apps.filter((a) => !recordsOnly(a))} hidden={menuBar.hiddenApps} onChange={(hiddenApps) => patch({ hiddenApps })} />
        )}
      </Field>
      <Field label="Voice changer">
        <Switch label="Voice changer" checked={menuBar.voice} onChange={(voice) => patch({ voice })} />
      </Field>
      <Field label="Buttons">
        <ChosenButtons ids={menuBar.buttons} onChange={(buttons) => patch({ buttons })} />
      </Field>
    </Section>
  );
}

/** A checkbox per item. A hidden one that is not around now keeps its row, by id, so it can come back. */
function Shown({ items, hidden, onChange }: { items: readonly { id: string; name: string }[] | undefined; hidden: readonly string[]; onChange: (hidden: string[]) => void }) {
  if (!items) return null;
  const away = hidden.filter((id) => !items.some((i) => i.id === id)).map((id) => ({ id, name: id }));
  return (
    <div className="flex flex-wrap gap-x-5">
      {[...items, ...away].map(({ id, name }) => (
        <label key={id} className="flex h-7 min-w-0 items-center gap-2">
          <input
            type="checkbox"
            checked={!hidden.includes(id)}
            onChange={(e) => onChange(e.target.checked ? hidden.filter((h) => h !== id) : [...hidden, id])}
          />
          <span className="truncate">{name}</span>
        </label>
      ))}
    </div>
  );
}

/** The buttons in the panel, in order, and a select with the rest of every layout's. */
function ChosenButtons({ ids, onChange }: { ids: readonly string[]; onChange: (ids: string[]) => void }) {
  const profiles = useProfiles();
  const all = profiles.flatMap((profile) =>
    profile.pages.flatMap((page) =>
      page.controls.flatMap(({ id, kind, style }) =>
        kind.type === "button" && kind.action
          ? [{ id, name: style.label || describeAction(kind.action), layout: profiles.length > 1 ? profile.name : "" }]
          : [],
      ),
    ),
  );
  const chosen = ids.flatMap((id) => all.find((b) => b.id === id) ?? []);
  // Saved without the ones that no longer exist, so positions match what is listed.
  const save = (buttons: readonly { id: string }[]) => onChange(buttons.map((b) => b.id));
  return (
    <div className="flex max-w-xs flex-col">
      {chosen.map((button, i) => (
        <div key={button.id} className="flex h-7 items-center">
          <span className="min-w-0 flex-1 truncate">
            {button.name}
            {button.layout && <span className="text-muted"> · {button.layout}</span>}
          </span>
          <IconButton icon="arrow-up" label={`Move ${button.name} up`} disabled={i === 0} onClick={() => save(moveItem(chosen, i, i - 1))} />
          <IconButton icon="arrow-down" label={`Move ${button.name} down`} disabled={i === chosen.length - 1} onClick={() => save(moveItem(chosen, i, i + 1))} />
          <IconButton icon="x" label={`Remove ${button.name}`} onClick={() => save(chosen.filter((b) => b.id !== button.id))} />
        </div>
      ))}
      <Select
        ariaLabel="Add a button"
        placeholder="Add a button…"
        value=""
        options={all
          .filter((b) => !ids.includes(b.id))
          .map((b) => ({ value: b.id, label: b.layout ? `${b.layout}: ${b.name}` : b.name }))}
        onChange={(id) => save([...chosen, { id }])}
      />
    </div>
  );
}
