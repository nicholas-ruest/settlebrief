// Shape of the JSON produced by the Rust `View`. Checked against real output in tests.
export type Verdict = 'no' | 'partial' | 'supports';
export type CellState = 'read' | 'needed' | 'settled' | 'irrelevant';
export type Status = 'covered' | 'partial' | 'gap' | 'open' | 'skipped';
export type Goal = 'outline' | 'screen';

export interface Cell {
  evidence: string; title: string; body: string; kind: string; sector: string;
  year: number; millipages: number; source: string;
  state: CellState; verdict: Verdict | null; cited: boolean;
}
export interface Row {
  requirement: string; section: string; points: number; text: string; label: string; title: string; mandatory: boolean;
  status: Status; cells: Cell[];
  excluded: { evidence: string; title: string; year: number }[];
  note: string; truncated: number;
}
export interface View {
  title: string; can_undo: boolean;
  sections: { number: string; title: string }[];
  goal: Goal; citations: number; screen: boolean | null; hidden_removed: number; detached: number;
  effort: { eligible: number; read: number; needed: number; avoided: number };
  rows: Row[];
  queue: { requirement: string; evidence: string }[];
  budget: {
    estimated: number; limit: number | null; over: boolean;
    parts: { number: string; estimated: number; target: number | null }[];
  };
  solicitation_text: string; evidence_text: string; policy: string;
}
export type Command =
  | { type: 'sample' }
  | { type: 'undo' }
  | { type: 'sources'; solicitation: string; evidence: string; policy: string }
  | { type: 'judge'; requirement: string; evidence: string; verdict: Verdict | null; note?: string }
  | { type: 'note'; requirement: string; note: string }
  | { type: 'settings'; goal: Goal; citations: number };
