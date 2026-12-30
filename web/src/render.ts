// Presentation only: every state, status and count below is computed in Rust.
import { h } from './dom';
import type { Cell, Row, Status, Verdict, View } from './contract';

export interface Actions {
  select(requirement: string, evidence?: string): void;
  judge(requirement: string, evidence: string, verdict: Verdict | null): void;
  note(requirement: string, note: string): void;
  next(): void;
  exportWord(): void;
  goDocument(): void;
}
export interface Selection { requirement: string; evidence: string | null; bound: string | null }

const STATUS: Record<Status, string> = {
  covered: 'Supported', partial: 'Partial support only', gap: 'No eligible support',
  open: 'Evidence to read', skipped: 'Not needed for this screen',
};
const MARK: Record<Status, string> = { covered: '●', partial: '◐', gap: '✕', open: '○', skipped: '–' };
const VERDICT: Record<Verdict, string> = { supports: 'You marked it as supporting', partial: 'You marked it as partial', no: 'You ruled it out' };

export const pages = (milli: number): string => (milli / 1000).toFixed(1);

function cellSummary(cell: Cell): string {
  if (cell.verdict) return VERDICT[cell.verdict];
  if (cell.state === 'needed') return 'Unread';
  if (cell.state === 'settled') return 'Can be skipped: preferred support is already in place';
  return 'Not needed for the current question';
}

export function navigator(view: View, selected: string, actions: Actions): HTMLElement {
  return h('nav', { 'aria-label': 'Outline' },
    ...view.sections.map((section) => h('section', {},
      h('h3', {}, h('span', { class: 'num' }, section.number), section.title),
      h('ul', {}, ...view.rows.filter((r) => r.section === section.number).map((row) => h('li', {},
        h('button', {
          class: `nav-item ${row.status}`, 'data-key': `nav-${row.requirement}`,
          'aria-current': row.requirement === selected ? 'true' : undefined, title: row.text,
          onclick: () => actions.select(row.requirement),
        },
        h('span', { class: 'mark', 'aria-hidden': 'true' }, MARK[row.status]),
        h('span', { class: 'nav-text' }, h('small', {}, row.requirement), row.title),
        h('span', { class: 'sr-only' }, `, ${STATUS[row.status]}`))))))));
}

function verdictLine(view: View): HTMLElement | null {
  if (view.goal !== 'screen') return null;
  const blockers = view.rows.filter((r) => r.mandatory && r.status === 'gap').map((r) => r.requirement);
  const [tone, text] = !view.rows.some((r) => r.mandatory)
    ? ['open', 'No mandatory requirement was found, so there is nothing to screen.']
    : view.screen === true
    ? ['yes', 'Every mandatory requirement has supporting evidence.']
    : view.screen === false
      ? ['no', `Not ready to bid: ${blockers.join(', ') || 'a mandatory requirement'} has no full support in your library.`]
      : ['open', 'Still open. Read the highlighted evidence to settle whether you can bid.'];
  return h('p', { class: `screen-line ${tone}`, role: 'status' }, text);
}

/** The evidence panel and the page must agree on which excerpt is being read. */
export function openCell(row: Row, selection: Selection): Cell | null {
  return row.cells.find((c) => c.evidence === selection.evidence)
    ?? row.cells.find((c) => c.state === 'needed') ?? row.cells.find((c) => c.cited) ?? null;
}

function block(row: Row, selection: Selection, actions: Actions): HTMLElement {
  const active = row.requirement === selection.requirement;
  const cited = row.cells.filter((c) => c.cited);
  return h('article', { class: `req ${row.status}${active ? ' active' : ''}`, id: `req-${row.requirement}` },
    h('button', {
      class: 'req-head', 'data-key': `req-${row.requirement}`, 'aria-pressed': active ? 'true' : 'false',
      onclick: () => actions.select(row.requirement),
    },
    h('span', { class: 'req-id' }, row.requirement),
    h('span', { class: 'req-text' }, row.text)),
    h('p', { class: 'req-meta' },
      `${row.mandatory ? 'Mandatory' : 'Desirable'}${row.points ? ` · ${row.points} points` : ''} · `,
      h('span', { class: `status ${row.status}` }, STATUS[row.status])),
    ...cited.map((c) => h('blockquote', { class: `cite${selection.bound === `${row.requirement}/${c.evidence}` ? ' just-bound' : ''}` },
      h('p', {}, c.body),
      h('footer', {}, 'Proof from ', h('button', { class: 'link', 'data-key': `cite-${row.requirement}-${c.evidence}`, onclick: () => actions.select(row.requirement, c.evidence) }, `${c.evidence}, ${c.title}`),
        ` (${c.year}) · ${c.verdict === 'partial' ? 'partial' : 'supports'} · source ${c.source}`))),
    active && openCell(row, selection) && !openCell(row, selection)?.cited
      ? h('p', { class: 'reading' }, h('strong', {}, `Reading ${openCell(row, selection)?.evidence}`), ` ${openCell(row, selection)?.title}. Your verdict decides whether it is cited here.`)
      : null,
    row.status === 'gap' ? h('p', { class: 'gap-note' }, 'Nothing eligible in the library supports this. Add evidence under Sources, or plan a teaming partner or an exception.') : null,
    active || row.note ? h('label', { class: 'note' }, h('span', {}, 'Response note'),
      (() => {
        const area = h('textarea', { rows: '2', maxlength: '2000', 'data-key': `note-${row.requirement}`, placeholder: 'How you will answer this…',
          onchange: (e) => actions.note(row.requirement, (e.target as HTMLTextAreaElement).value) });
        area.value = row.note;
        return area;
      })()) : null);
}

export function paper(view: View, selection: Selection, actions: Actions): HTMLElement {
  const { budget } = view;
  const length = `About ${pages(budget.estimated)} pages of material${budget.limit ? `; the limit is ${budget.limit / 1000}` : ''}${budget.over ? '. Over the limit' : ''}.`;
  return h('div', { class: 'paper' },
    h('header', { class: 'title-block' },
      h('p', { class: 'kicker' }, 'Response outline'),
      h('h1', {}, view.title),
      h('p', { class: budget.over ? 'length over' : 'length' }, length),
      view.hidden_removed ? h('p', { class: 'length over' }, `${view.hidden_removed} invisible characters were removed from the solicitation.`) : null,
      view.detached ? h('p', { class: 'length over', role: 'status' }, `${view.detached} earlier verdict${view.detached === 1 ? '' : 's'} no longer apply because the text or rule changed. Read those pairs again.`) : null,
      verdictLine(view)),
    ...view.sections.map((section) => {
      const part = budget.parts.find((p) => p.number === section.number);
      return h('section', { class: 'part' },
        h('h2', {}, h('span', { class: 'num' }, section.number), section.title),
        part ? h('p', { class: 'part-length' }, `${pages(part.estimated)} pp${part.target ? ` of roughly ${pages(part.target)} pp by points` : ''}`) : null,
        ...view.rows.filter((r) => r.section === section.number).map((r) => block(r, selection, actions)));
    }));
}

export function margin(view: View, selection: Selection, actions: Actions): HTMLElement {
  const row = view.rows.find((r) => r.requirement === selection.requirement);
  if (!row) return h('aside', { 'aria-label': 'Evidence' }, h('p', {}, 'Choose a requirement.'));
  const open = openCell(row, selection);
  const settledHere = !row.cells.some((c) => c.state === 'needed');
  const nextUp = view.queue.find((a) => a.requirement !== row.requirement) ?? view.queue[0];
  const boundHere = selection.bound?.startsWith(`${row.requirement}/`) ? selection.bound.split('/')[1] : null;

  const card = (cell: Cell): HTMLElement => {
    const choose = (verdict: Verdict, label: string, key: string) => h('button', {
      class: `verdict ${verdict}`, 'data-key': `v-${verdict}`, 'aria-pressed': cell.verdict === verdict ? 'true' : 'false',
      'aria-keyshortcuts': key, onclick: () => actions.judge(row.requirement, cell.evidence, verdict),
    }, label, h('kbd', { 'aria-hidden': 'true' }, key));
    return h('li', { class: `ev open ${cell.state}${cell.cited ? ' cited' : ''}` },
      h('p', { class: 'relation' },
        h('span', { class: 'chip source' }, `Source ${cell.evidence}`),
        h('span', { class: 'link-word' }, cell.cited ? 'is cited under' : cell.verdict ? 'was judged for' : 'is being checked for'),
        h('span', { class: 'chip' }, `${row.requirement} ${row.title}`)),
      h('p', { class: 'ev-source' }, `${cell.evidence} · ${cell.kind} · ${cell.sector} · ${cell.year} · ${pages(cell.millipages)} pp`),
      h('h3', {}, cell.title),
      h('p', { class: 'ev-body' }, cell.body),
      h('p', { class: 'ev-ask' }, `Does this support ${row.requirement}: ${row.label.charAt(0).toLowerCase()}${row.label.slice(1)}?`),
      h('div', { class: 'verdicts', role: 'group', 'aria-label': `Verdict for ${cell.evidence}` },
        choose('supports', 'Supports', '1'), choose('partial', 'Partly', '2'), choose('no', 'No', '3')),
      cell.verdict ? h('button', { class: 'link', 'data-key': 'retract', onclick: () => actions.judge(row.requirement, cell.evidence, null) }, 'Clear my verdict') : null);
  };
  const line = (cell: Cell): HTMLElement => h('li', { class: `ev ${cell.state}${cell.cited ? ' cited' : ''}` },
    h('button', { class: 'ev-line', 'data-key': `ev-${cell.evidence}`, onclick: () => actions.select(row.requirement, cell.evidence) },
      h('strong', {}, `${cell.evidence}  ${cell.title}`), h('span', {}, cellSummary(cell))));

  return h('aside', { 'aria-label': 'Evidence' },
    h('h2', {}, 'Evidence for ', h('span', { class: 'req-id' }, row.requirement)),
    h('p', { class: 'margin-req' }, row.text),
    boundHere ? h('p', { class: 'bound', role: 'status' }, `${boundHere} is now cited under ${row.requirement}. `,
      h('button', { class: 'link', 'data-key': 'see', onclick: () => actions.goDocument() }, 'See it in the outline')) : null,
    open ? h('ul', { class: 'evidence' }, card(open)) : null,
    row.cells.length > (open ? 1 : 0) ? h('h3', { class: 'others' }, open ? 'Other candidates' : 'Candidates') : null,
    row.cells.length ? h('ul', { class: 'evidence rest' }, ...row.cells.filter((c) => c !== open).map(line))
      : h('p', { class: 'empty' }, row.excluded.length ? 'Your eligibility rule excluded every match.' : 'No shared wording found in your library. It may describe this differently; check before calling it a gap.'),
    row.truncated ? h('p', { class: 'excluded' }, `${row.truncated} further eligible matches are not shown; only the 8 most relevant are read.`) : null,
    row.excluded.length ? h('details', { class: 'excluded' }, h('summary', {}, `${row.excluded.length} excluded by your rule`),
      h('ul', {}, ...row.excluded.map((x) => h('li', {}, `${x.evidence}  ${x.title} (${x.year})`)))) : null,
    settledHere && view.queue.length ? h('button', { class: 'primary next', 'data-key': 'next', onclick: () => actions.next() },
      `Next: ${nextUp?.requirement}`) : null,
    !view.queue.length ? h('div', { class: 'done', role: 'status' },
      h('p', {}, view.goal === 'screen' ? 'The bid screen is settled. No more reading changes the answer.' : 'The outline is settled. No unread item would change what is cited.'),
      h('button', { class: 'primary', 'data-key': 'done-export', onclick: () => actions.exportWord() }, 'Download Word outline')) : null);
}

export function progress(view: View): string {
  const { needed, avoided, read } = view.effort;
  const skip = avoided ? `, ${avoided} you can skip` : '';
  return needed ? `${read} read, up to ${needed} still in play${skip}` : `Settled after reading ${read}${skip}`;
}
