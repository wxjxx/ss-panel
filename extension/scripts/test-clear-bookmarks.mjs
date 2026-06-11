import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';
import vm from 'node:vm';
import ts from 'typescript';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);

function loadTsModule(path) {
  const filename = resolve(root, path);
  const source = readFileSync(filename, 'utf8');
  const compiled = ts.transpileModule(source, {
    compilerOptions: {
      module: ts.ModuleKind.CommonJS,
      target: ts.ScriptTarget.ES2022,
      esModuleInterop: true,
    },
    fileName: filename,
  }).outputText;
  const exports = {};
  const context = vm.createContext({
    exports,
    module: { exports },
    require,
    console,
  });
  vm.runInContext(compiled, context, { filename });
  return context.module.exports;
}

const { clearBookmarkItems } = loadTsModule('src/utils/clearBookmarks.ts');

const deleted = [];
const count = await clearBookmarkItems(
  [
    { id: 'item-1', title: 'A' },
    { id: 'item-2', title: 'B' },
  ],
  async (id) => { deleted.push(id); },
);

assert.equal(count, 2);
assert.equal(JSON.stringify(deleted), JSON.stringify(['item-1', 'item-2']));

const emptyCount = await clearBookmarkItems([], async () => {
  throw new Error('delete should not be called for empty input');
});
assert.equal(emptyCount, 0);

console.log('clear bookmarks tests passed');
