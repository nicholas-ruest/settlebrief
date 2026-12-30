import './style.css';
import init, { Engine } from './pkg/sb_wasm';
import wasmUrl from './pkg/sb_wasm_bg.wasm?url';
import type { Command, Goal, View } from './contract';
import { h } from './dom';
import { margin, navigator as outlineNav, paper, progress, type Actions, type Selection } from './render';
import type { RuleEditor } from './editor';

const STORE = 'settlebrief.v1';
type Pane = 'outline' | 'document' | 'evidence';

let engine: Engine;
let view: View;
let selection: Selection = { requirement: '', evidence: null, bound: null };
let pane: Pane = 'document';
let problem = '';

const root = document.getElementById('app') as HTMLElement;
const toBase64 = (bytes: Uint8Array): string => btoa(Array.from(bytes, (b) => String.fromCharCode(b)).join(''));
const fromBase64 = (text: string): Uint8Array => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));

function persist(): void {
  try {
    localStorage.setItem(STORE, toBase64(engine.save()));
  } catch {
    problem = 'This browser would not store your work. Use “Save file” before you close the tab.';
  }
}

/** Run a command. On rejection nothing changes and the reason is shown. */
function run(command: Command): boolean {
  try {
    view = JSON.parse(engine.apply(JSON.stringify(command))) as View;
    problem = '';
    persist();
    return true;
  } catch (error) {
    problem = `${String(error)}. Your work is unchanged.`;
    return false;
  }
}

function focusKey(key: string): void {
  root.querySelector<HTMLElement>(`[data-key="${CSS.escape(key)}"]`)?.focus({ preventScroll: true });
}

function showRequirement(): void {
  document.getElementById(`req-${selection.requirement}`)?.scrollIntoView({ block: 'center' });
}

const actions: Actions = {
  select(requirement, evidence) {
    const fromDocument = (document.activeElement?.getAttribute('data-key') ?? '').startsWith('req-');
    selection = { requirement, evidence: evidence ?? null, bound: null };
    if (window.matchMedia('(max-width: 900px)').matches) pane = evidence || fromDocument ? 'evidence' : 'document';
    render();
    if (!fromDocument) showRequirement();
  },
  judge(requirement, evidence, verdict) {
    if (!run({ type: 'judge', requirement, evidence, verdict })) return render();
    const cited = view.rows.find((r) => r.requirement === requirement)?.cells.some((c) => c.evidence === evidence && c.cited) ?? false;
    selection = { requirement, evidence: cited ? evidence : null, bound: cited ? `${requirement}/${evidence}` : null };
    const row = view.rows.find((r) => r.requirement === requirement);
    const unread = row?.cells.find((c) => c.state === 'needed');
    if (unread && !cited) selection.evidence = unread.evidence;
    render();
    showRequirement();
    focusKey(root.querySelector('[data-key="next"]') ? 'next' : 'v-supports');
  },
  note(requirement, note) {
    // No redraw here: replacing the page would swallow the click that moved focus,
    // and a rejected note must stay in the box.
    if (run({ type: 'note', requirement, note })) root.querySelector('[data-key="undo"]')?.removeAttribute('disabled');
    else root.querySelector('.bar')?.after(h('div', { class: 'alert', role: 'alert' }, problem));
  },
  next() {
    const ask = view.queue.find((a) => a.requirement !== selection.requirement) ?? view.queue[0];
    if (!ask) return;
    selection = { requirement: ask.requirement, evidence: ask.evidence, bound: null };
    render();
    showRequirement();
    focusKey('v-supports');
  },
  exportWord() {
    download(engine.docx(), 'response-outline.docx', 'application/vnd.openxmlformats-officedocument.wordprocessingml.document');
  },
  goDocument() {
    pane = 'document';
    render();
    showRequirement();
  },
};

function download(data: Uint8Array | string, name: string, type: string): void {
  const url = URL.createObjectURL(new Blob([data as BlobPart], { type }));
  h('a', { href: url, download: name }).click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

async function openFile(input: HTMLInputElement): Promise<void> {
  const file = input.files?.[0];
  input.value = '';
  if (!file) return;
  if (file.size > 16_000_000) problem = 'That file is larger than 16 MB. Your work is unchanged.';
  else {
    try {
      view = JSON.parse(engine.load(new Uint8Array(await file.arrayBuffer()))) as View;
      problem = '';
      selection = firstSelection();
      persist();
    } catch (error) {
      problem = `${String(error)}. Your work is unchanged.`;
    }
  }
  render();
}

function firstSelection(): Selection {
  const ask = view.queue[0];
  return { requirement: ask?.requirement ?? view.rows[0]?.requirement ?? '', evidence: ask?.evidence ?? null, bound: null };
}

function openSources(): void {
  const fields = { solicitation: view.solicitation_text, evidence: view.evidence_text };
  let editor: RuleEditor | null = null;
  let closed = false;
  let policy = view.policy;
  const error = h('p', { class: 'error', role: 'alert' });
  const area = (key: 'solicitation' | 'evidence', label: string, help: string) => {
    const text = h('textarea', { 'aria-label': label, spellcheck: 'false', oninput: (e) => { fields[key] = (e.target as HTMLTextAreaElement).value; } });
    text.value = fields[key];
    return h('div', {}, h('p', { class: 'help' }, help), text);
  };
  const host = h('div', { class: 'rule-host' });
  const panels = {
    Solicitation: area('solicitation', 'Solicitation text', 'Paste the request. Mark sections with “## 1.2 Title”. Optional: “Page limit: 20”. Sentences using shall, must, required, should or may become requirements.'),
    'Evidence library': area('evidence', 'Evidence library', 'One block per item: “## Title | id: E1 | kind: case-study | year: 2025 | sector: public | pages: 0.5”, then the text.'),
    'Eligibility rule': h('div', {}, h('p', { class: 'help' }, 'A Starlark function, eligible(req, ev). Items it rejects are never put in front of you.'), host),
  };
  const tabs = h('div', { role: 'tablist', class: 'tabs' });
  const body = h('div', { class: 'tab-body' });
  const show = async (name: keyof typeof panels) => {
    for (const tab of tabs.children) tab.setAttribute('aria-selected', String(tab.textContent === name));
    body.replaceChildren(panels[name]);
    if (name === 'Eligibility rule' && !editor) {
      const { mount } = await import('./editor');
      if (!closed) editor ??= mount(host, policy);
    }
  };
  for (const name of Object.keys(panels) as (keyof typeof panels)[]) tabs.append(h('button', { role: 'tab', type: 'button', onclick: () => void show(name) }, name));
  const close = () => { closed = true; policy = editor?.value() ?? policy; editor?.dispose(); dialog.close(); dialog.remove(); };
  const dialog = h('dialog', { class: 'sources', 'aria-labelledby': 'sources-title', oncancel: (e) => { e.preventDefault(); close(); } },
    h('h2', { id: 'sources-title' }, 'Sources'), tabs, body, error,
    h('div', { class: 'dialog-actions' },
      h('button', { type: 'button', onclick: close }, 'Cancel'),
      h('button', { type: 'button', class: 'primary', onclick: () => {
        if (!run({ type: 'sources', ...fields, policy: editor?.value() ?? policy })) {
          error.textContent = problem;
          editor?.mark(problem);
          problem = '';
          return;
        }
        close();
        if (!view.rows.some((r) => r.requirement === selection.requirement)) selection = firstSelection();
        render();
      } }, 'Apply changes')));
  document.body.append(dialog);
  dialog.showModal();
  void show('Solicitation');
}

function toolbar(): HTMLElement {
  const mode = (goal: Goal, label: string) => h('button', {
    'aria-pressed': String(view.goal === goal), 'data-key': `mode-${goal}`,
    onclick: () => { if (run({ type: 'settings', goal, citations: view.citations })) { selection = firstSelection(); } render(); },
  }, label);
  const picker = h('input', { type: 'file', accept: '.settlebrief', class: 'sr-only', tabindex: '-1', 'aria-label': 'Open a saved workspace file', onchange: (e) => void openFile(e.target as HTMLInputElement) });
  const depth = h('select', { 'data-key': 'depth', onchange: (e) => { run({ type: 'settings', goal: view.goal, citations: Number((e.target as HTMLSelectElement).value) }); render(); } },
    ...[1, 2, 3].map((n) => h('option', { value: String(n) }, `${n}`)));
  depth.value = String(view.citations);
  const item = (label: string, onclick: () => void) => h('button', { onclick: (e) => { const menu = (e.target as HTMLElement).closest('details'); menu?.removeAttribute('open'); menu?.querySelector('summary')?.focus(); onclick(); } }, label);
  return h('header', { class: 'bar' },
    h('p', { class: 'brand' }, 'Settlebrief'),
    h('div', { class: 'modes', role: 'group', 'aria-label': 'Question' }, mode('outline', 'Build outline'), mode('screen', 'Bid screen')),
    h('p', { class: 'progress', role: 'status' }, progress(view)),
    h('div', { class: 'tools' },
      h('button', { 'data-key': 'undo', disabled: !view.can_undo, onclick: () => { if (run({ type: 'undo' })) selection = firstSelection(); render(); } }, 'Undo'),
      h('button', { 'data-key': 'sources', onclick: openSources }, 'Sources'),
      h('details', { class: 'menu' }, h('summary', { 'data-key': 'menu' }, 'Export'),
        h('div', {},
          item('Word outline (.docx)', () => actions.exportWord()),
          item('Markdown (.md)', () => download(engine.markdown(), 'response-outline.md', 'text/markdown')),
          item('Save workspace file', () => download(engine.save(), 'outline.settlebrief', 'application/octet-stream')),
          item('Open workspace file', () => picker.click()),
          h('label', {}, 'Citations per requirement ', depth),
          item('Start over with the sample', () => { if (run({ type: 'sample' })) selection = firstSelection(); render(); }))),
      picker));
}

function render(): void {
  const focused = document.activeElement?.getAttribute('data-key');
  const scroll = document.getElementById('document')?.scrollTop ?? 0;
  const switcher = (name: Pane, label: string) => h('button', { 'aria-pressed': String(pane === name), 'data-key': `pane-${name}`, onclick: () => { pane = name; render(); if (name === 'document') showRequirement(); } }, label);
  root.replaceChildren(
    toolbar(),
    problem ? h('div', { class: 'alert', role: 'alert' }, problem, h('button', { onclick: () => { problem = ''; render(); } }, 'Dismiss')) : '',
    h('div', { class: 'desk', 'data-pane': pane },
      outlineNav(view, selection.requirement, actions),
      h('main', { id: 'document', tabindex: '-1' }, paper(view, selection, actions)),
      margin(view, selection, actions)),
    h('div', { class: 'switcher', role: 'group', 'aria-label': 'View' }, switcher('outline', 'Contents'), switcher('document', 'Outline'),
      switcher('evidence', 'Evidence')));
  const main = document.getElementById('document');
  if (main) main.scrollTop = scroll;
  if (focused) focusKey(focused);
}

const openMenu = (): HTMLDetailsElement | null => root.querySelector('details.menu[open]');

// The export menu closes like a menu: Escape returns focus, a click outside dismisses it.
document.addEventListener('keydown', (event) => {
  const menu = openMenu();
  if (event.key !== 'Escape' || !menu) return;
  menu.removeAttribute('open');
  menu.querySelector('summary')?.focus();
});
document.addEventListener('click', (event) => {
  const menu = openMenu();
  if (menu && !menu.contains(event.target as Node)) menu.removeAttribute('open');
}, true);

document.addEventListener('keydown', (event) => {
  const target = event.target as HTMLElement;
  // Single-key shortcuts act only while focus is inside the evidence panel.
  if (event.repeat || event.metaKey || event.ctrlKey || event.altKey || !target.closest('aside') || target.closest('input, textarea, select')) return;
  const verdict = ({ '1': 'supports', '2': 'partial', '3': 'no' } as const)[event.key as '1' | '2' | '3'];
  if (verdict) root.querySelector<HTMLButtonElement>(`aside [data-key="v-${verdict}"]`)?.click();
});

// Another tab saved: adopt its state rather than overwrite it on the next change.
window.addEventListener('storage', (event) => {
  if (event.key !== STORE || !event.newValue || !engine) return;
  try {
    view = JSON.parse(engine.load(fromBase64(event.newValue))) as View;
    if (!view.rows.some((r) => r.requirement === selection.requirement)) selection = firstSelection();
    problem = 'Updated with changes made in another tab.';
    render();
  } catch { /* keep this tab's state */ }
});

async function boot(): Promise<void> {
  await init({ module_or_path: wasmUrl });
  engine = new Engine();
  let restored = false;
  const saved = (() => { try { return localStorage.getItem(STORE); } catch { return null; } })();
  if (saved) {
    try {
      view = JSON.parse(engine.load(fromBase64(saved))) as View;
      restored = true;
    } catch {
      // Keep the unreadable data; the sample must not overwrite the only copy.
      try { localStorage.setItem(`${STORE}.unreadable`, saved); } catch { /* storage is full or blocked */ }
      problem = 'Your saved outline could not be read, so the sample is shown. The unreadable copy was kept in this browser.';
    }
  }
  if (!restored) {
    const note = problem;
    run({ type: 'sample' });
    problem = note;
  }
  selection = firstSelection();
  render();
}

boot().catch((error: unknown) => {
  root.replaceChildren(h('p', { class: 'loading', role: 'alert' }, `Settlebrief needs WebAssembly and could not start: ${String(error)}`));
});
