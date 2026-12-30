import type { Plugin } from 'vite';
import { defineConfig } from 'vitest/config';

// Monaco ships its own copy of DOMPurify (3.4.17 in 0.58.0). Route that import to
// the audited npm package so the advisory fix reaches the shipped bundle.
const patchedPurify: Plugin = {
  name: 'patched-dompurify',
  enforce: 'pre',
  async resolveId(source, importer) {
    if (source.endsWith('dompurify/dompurify.js') && importer?.includes('monaco-editor')) {
      return this.resolve('dompurify', importer, { skipSelf: true });
    }
    return null;
  },
};

export default defineConfig({ test: { include: ['tests/**/*.test.ts'] }, base: './', plugins: [patchedPurify], build: { target: 'es2022', chunkSizeWarningLimit: 4000 } });
