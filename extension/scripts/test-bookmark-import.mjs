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
    URL,
  });
  vm.runInContext(compiled, context, { filename });
  return context.module.exports;
}

const { planChromeBookmarkImport } = loadTsModule('src/utils/chromeBookmarks.ts');

const tree = [
  {
    id: '0',
    title: '',
    children: [
      {
        id: '1',
        title: 'Bookmarks Bar',
        children: [
          { id: '2', title: 'Existing', url: 'https://example.com/' },
          { id: '3', title: 'OpenAI', url: 'https://openai.com/' },
          {
            id: '4',
            title: 'Dev',
            children: [
              { id: '5', title: 'GitHub', url: 'https://github.com' },
              { id: '6', title: 'GitHub duplicate', url: 'https://github.com/' },
            ],
          },
        ],
      },
    ],
  },
];

const plan = planChromeBookmarkImport(tree, {
  categories: [
    { id: 'cat-existing', name: 'Dev', sortOrder: 0 },
  ],
  items: [
    {
      id: 'item-existing',
      title: 'Existing',
      url: 'https://example.com',
      sortOrder: 0,
      createdAt: '2026-01-01T00:00:00.000Z',
      updatedAt: '2026-01-01T00:00:00.000Z',
    },
  ],
});

assert.equal(JSON.stringify(
  plan.categoriesToCreate.map((category) => category.name),
), JSON.stringify(['Bookmarks Bar']));
assert.equal(plan.itemsToCreate.length, 2);
assert.equal(JSON.stringify(
  plan.itemsToCreate.map((item) => [item.title, item.url, item.categoryName]),
), JSON.stringify([
    ['OpenAI', 'https://openai.com/', 'Bookmarks Bar'],
    ['GitHub', 'https://github.com', 'Dev'],
  ]));
assert.equal(plan.skippedDuplicates, 2);

console.log('bookmark import tests passed');
