// Microsoft Monaco, loaded only when the rules tab is opened.
import * as monaco from 'monaco-editor/esm/vs/editor/editor.api.js';
import 'monaco-editor/esm/vs/basic-languages/python/python.contribution.js';
import Worker from 'monaco-editor/esm/vs/editor/editor.worker.js?worker';

self.MonacoEnvironment = { getWorker: () => new Worker() };

export interface RuleEditor { value(): string; mark(message: string | null): void; dispose(): void }

export function mount(host: HTMLElement, source: string): RuleEditor {
  const editor = monaco.editor.create(host, {
    value: source, language: 'python', minimap: { enabled: false }, automaticLayout: true,
    scrollBeyondLastLine: false, tabSize: 4, fontSize: 13, ariaLabel: 'Eligibility rule, Starlark. Press Control M to move focus with Tab.',
  });
  return {
    value: () => editor.getValue(),
    mark: (message) => {
      const model = editor.getModel();
      if (!model) return;
      const line = Number(/eligibility\.star:(\d+)/.exec(message ?? '')?.[1] ?? 0);
      monaco.editor.setModelMarkers(model, 'rule', message && line && line <= model.getLineCount()
        ? [{ message, severity: monaco.MarkerSeverity.Error, startLineNumber: line, endLineNumber: line, startColumn: 1, endColumn: model.getLineMaxColumn(line) }]
        : []);
    },
    dispose: () => { editor.getModel()?.dispose(); editor.dispose(); },
  };
}
