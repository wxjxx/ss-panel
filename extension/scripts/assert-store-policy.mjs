import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const readText = (path) => readFileSync(resolve(root, path), 'utf8');
const readJson = (path) => JSON.parse(readText(path));

for (const manifestPath of ['manifest.json', 'public/manifest.json']) {
  const manifest = readJson(manifestPath);
  const permissions = manifest.permissions ?? [];

  assert.deepEqual(
    permissions,
    ['search', 'activeTab', 'bookmarks'],
    `${manifestPath} should request only search, activeTab, and bookmarks permissions`
  );
}

const searchBar = readText('src/ui/SearchBar.vue');
assert.match(searchBar, /chrome\.search\.query/, 'SearchBar should use Chrome Search API');
assert.doesNotMatch(searchBar, /https:\/\/www\.google\.com\/search\?q=/, 'SearchBar should not hardcode Google search');
assert.doesNotMatch(searchBar, /ss-panel-search-engine|ss-panel-custom-engines/, 'SearchBar should not persist custom web search engines');

for (const path of ['src/ui/SettingsDialog.vue', 'src/settings/App.vue', 'src/ui/Sidebar.vue']) {
  const content = readText(path);
  assert.doesNotMatch(content, /搜索引擎/, `${path} should not expose search engine settings`);
  assert.doesNotMatch(content, /ss-panel-search-engine|ss-panel-custom-engines/, `${path} should not persist search engine settings`);
}
