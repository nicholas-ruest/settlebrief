// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import sample from './sample-view.json';
import type { View } from '../src/contract';
import { margin, navigator, paper, progress, type Actions } from '../src/render';

const view = sample as unknown as View;
const calls: string[] = [];
const actions: Actions = {
  select: () => {}, note: () => {}, next: () => {}, exportWord: () => {}, goDocument: () => {},
  judge: (r, e, v) => calls.push(`${r}/${e}/${v}`),
};
const selection = { requirement: 'R1-1', evidence: null, bound: null };

describe('contract', () => {
  it('matches the keys Rust actually emits', () => {
    expect(Object.keys(sample).sort()).toEqual(['budget', 'can_undo', 'citations', 'detached', 'effort', 'evidence_text', 'goal', 'hidden_removed', 'policy', 'queue', 'rows', 'screen', 'sections', 'solicitation_text', 'title']);
    expect(Object.keys(sample.rows[0]).sort()).toEqual(['cells', 'excluded', 'label', 'mandatory', 'note', 'points', 'requirement', 'section', 'status', 'text', 'title', 'truncated']);
    expect(Object.keys(sample.rows[0].cells[0]).sort()).toEqual(['body', 'cited', 'evidence', 'kind', 'millipages', 'sector', 'source', 'state', 'title', 'verdict', 'year']);
  });
});

describe('rendering', () => {
  it('shows every requirement with a status a screen reader can hear', () => {
    const nav = navigator(view, 'R1-1', actions);
    expect(nav.querySelectorAll('.nav-item')).toHaveLength(view.rows.length);
    expect(nav.textContent).toContain('No eligible support');
    expect(nav.querySelector('[aria-current="true"]')?.getAttribute('data-key')).toBe('nav-R1-1');
  });
  it('sends the chosen verdict for the open excerpt', () => {
    margin(view, selection, actions).querySelector<HTMLButtonElement>('[data-key="v-partial"]')?.click();
    expect(calls).toEqual(['R1-1/E1/partial']);
  });
  it('treats source text as text, not markup', () => {
    const hostile = structuredClone(view);
    hostile.title = '<img src=x onerror=alert(1)>';
    const page = paper(hostile, selection, actions);
    expect(page.querySelector('img')).toBeNull();
    expect(page.querySelector('h1')?.textContent).toBe(hostile.title);
  });
  it('words progress from the Rust counts', () => {
    expect(progress(view)).toBe('0 read, up to 13 still in play');
  });
});
