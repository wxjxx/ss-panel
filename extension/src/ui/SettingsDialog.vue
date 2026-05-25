<template>
  <div class="settings-overlay" @click.self="$emit('close')">
    <div class="settings-shell">
      <header class="settings-topbar">
        <span class="settings-title">系统设置</span>
        <button class="close-btn" @click="$emit('close')">
          <span class="material-symbols-outlined">close</span>
        </button>
      </header>

      <div class="settings-body">
        <Sidebar :activeKey="section" @select="section = $event" />

        <main class="settings-content">
          <!-- General -->
          <section v-if="section === 'general'" class="content-panel">
            <h2>通用设置</h2>
            <div class="setting-group">
              <label class="setting-label">导航页标题</label>
              <input v-model="panelTitle" placeholder="SS Panel" @change="saveTitle" />
            </div>
            <div class="setting-group">
              <label class="setting-label">后端地址</label>
              <input v-model="localBackendUrl" placeholder="http://localhost:3000" @change="saveBackend" />
            </div>
            <div class="setting-group">
              <label class="setting-label">数据源</label>
              <select v-model="localDataSource" @change="saveBackend">
                <option value="local">本地存储</option>
                <option value="remote">远程服务器</option>
              </select>
            </div>
            <div class="setting-group">
              <label class="setting-label">每行分类数</label>
              <select v-model="gridColumns" @change="saveColumns">
                <option value="auto">自适应</option>
                <option value="2">2列</option>
                <option value="3">3列</option>
                <option value="4">4列</option>
                <option value="5">5列</option>
              </select>
            </div>
            <div class="setting-group">
              <label class="setting-label">卡片每行书签数</label>
              <select v-model="tileColumns" @change="saveTileColumns">
                <option :value="'auto'">自适应</option>
                <option :value="4">4个</option>
                <option :value="5">5个</option>
                <option :value="6">6个</option>
                <option :value="8">8个</option>
              </select>
            </div>
          </section>

          <!-- Categories -->
          <section v-if="section === 'categories'" class="content-panel">
            <div class="panel-header">
              <h2>分类管理</h2>
              <button v-if="editingCat === null" class="btn-primary" @click="editingCat = {}">+ 新建分类</button>
            </div>
            <div class="table-wrap">
              <div v-for="cat in store.categories" :key="cat.id" class="table-row">
                <span>{{ cat.name }}</span>
                <div class="row-actions">
                  <button class="btn-link" @click="startEditCat(cat)">编辑</button>
                  <button class="btn-link danger" @click="onDeleteCat(cat.id)">删除</button>
                </div>
              </div>
              <div v-if="store.categories.length === 0" class="empty-hint">暂无分类</div>
            </div>
            <div v-if="editingCat !== null" class="inline-form">
              <input v-model="catFormName" placeholder="分类名称" @keyup.enter="saveCat" />
              <button class="btn-primary" @click="saveCat">{{ editingCat.id ? '更新' : '创建' }}</button>
              <button class="btn-secondary" @click="editingCat = null">取消</button>
            </div>
          </section>

          <!-- Icons -->
          <IconLibrary v-if="section === 'icons'" />

          <!-- Background -->
          <BackgroundSettings v-if="section === 'background'" />

          <!-- Search Engine -->
          <section v-if="section === 'search'" class="content-panel">
            <h2>搜索引擎</h2>
            <div class="setting-group">
              <label class="setting-label">默认搜索引擎</label>
              <div class="engine-list">
                <div v-for="eng in searchEngines" :key="eng.key"
                  class="engine-row"
                  :class="{ selected: eng.key === defaultEngine }"
                  @click="setDefaultEngine(eng.key)"
                >
                  <span class="engine-name">{{ eng.name }}</span>
                  <span class="engine-url-hint">{{ eng.url }}</span>
                  <span v-if="eng.key === defaultEngine" class="default-tag">默认</span>
                  <button v-if="eng.custom" class="btn-link danger" @click.stop="removeCustomEngine(eng.key)">删除</button>
                </div>
              </div>
            </div>
            <div class="setting-group">
              <label class="setting-label">添加自定义</label>
              <div class="inline-form">
                <input v-model="customEngineName" placeholder="引擎名称" />
                <input v-model="customEngineUrl" placeholder="搜索 URL，用 {q} 代替查询词" />
                <button class="btn-primary" @click="addCustomEngine">添加</button>
              </div>
            </div>
          </section>

          <!-- Data -->
          <section v-if="section === 'data'" class="content-panel">
            <h2>数据管理</h2>
            <div class="btn-row">
              <button class="btn-primary" @click="doExport">导出 JSON</button>
              <label class="btn-primary import-label">
                导入 JSON
                <input type="file" accept=".json" hidden @change="doImport" />
              </label>
            </div>
          </section>

          <!-- Users (admin) -->
          <UserManagement v-if="section === 'users'" />
        </main>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import { useStore } from '@/core/store';
import type { Category } from '@/core/types';
import Sidebar from '@/ui/Sidebar.vue';
import UserManagement from '@/settings/UserManagement.vue';
import IconLibrary from '@/settings/IconLibrary.vue';
import BackgroundSettings from '@/settings/BackgroundSettings.vue';

defineEmits<{ close: [] }>();

const store = useStore();
const section = ref('general');

// ── Title ──
const TITLE_KEY = 'ss-panel-title';
const panelTitle = ref(localStorage.getItem(TITLE_KEY) || 'SS Panel');

function saveTitle() {
  localStorage.setItem(TITLE_KEY, panelTitle.value || 'SS Panel');
  window.dispatchEvent(new StorageEvent('storage', { key: TITLE_KEY }));
}

// ── Backend ──
const localBackendUrl = ref(store.settings.backendUrl);
const localDataSource = ref(store.settings.dataSource);

async function saveBackend() {
  await store.updateSettings({ backendUrl: localBackendUrl.value, dataSource: localDataSource.value as 'local' | 'remote' });
}

// ── Grid Columns ──
const COLUMNS_KEY = 'ss-panel-columns';
const TILE_COLUMNS_KEY = 'ss-panel-tile-columns';

const gridColumns = ref(localStorage.getItem(COLUMNS_KEY) || 'auto');
const tileColumns = ref<string | number>(localStorage.getItem(TILE_COLUMNS_KEY) || 'auto');

function saveColumns() {
  localStorage.setItem(COLUMNS_KEY, gridColumns.value);
  window.dispatchEvent(new StorageEvent('storage', { key: COLUMNS_KEY }));
}

function saveTileColumns() {
  localStorage.setItem(TILE_COLUMNS_KEY, String(tileColumns.value));
  window.dispatchEvent(new StorageEvent('storage', { key: TILE_COLUMNS_KEY }));
}

// ── Search Engine ──
interface SearchEngine {
  key: string;
  name: string;
  url: string;
  custom?: boolean;
}

const ENGINE_KEY = 'ss-panel-search-engine';
const CUSTOM_ENGINES_KEY = 'ss-panel-custom-engines';

const builtinEngines: SearchEngine[] = [
  { key: 'google', name: 'Google', url: 'https://www.google.com/search?q=' },
  { key: 'bing', name: 'Bing', url: 'https://www.bing.com/search?q=' },
  { key: 'duckduckgo', name: 'DuckDuckGo', url: 'https://duckduckgo.com/?q=' },
  { key: 'baidu', name: '百度', url: 'https://www.baidu.com/s?wd=' },
  { key: 'github', name: 'GitHub', url: 'https://github.com/search?q=' },
];

function loadCustomEngines(): SearchEngine[] {
  try { return JSON.parse(localStorage.getItem(CUSTOM_ENGINES_KEY) || '[]'); }
  catch { return []; }
}

function saveCustomEngines(engines: SearchEngine[]) {
  localStorage.setItem(CUSTOM_ENGINES_KEY, JSON.stringify(engines));
}

const defaultEngine = ref(localStorage.getItem(ENGINE_KEY) || 'google');
const customEngineName = ref('');
const customEngineUrl = ref('');
const searchEngines = ref<SearchEngine[]>([...builtinEngines, ...loadCustomEngines()]);

function setDefaultEngine(key: string) {
  defaultEngine.value = key;
  localStorage.setItem(ENGINE_KEY, key);
}

function addCustomEngine() {
  const name = customEngineName.value.trim();
  let url = customEngineUrl.value.trim();
  if (!name || !url) return;
  if (!url.includes('{q}') && !url.includes('%s')) {
    alert('URL 必须包含 {q} 作为查询占位符');
    return;
  }
  url = url.replace('{q}', '');
  const engines = loadCustomEngines();
  engines.push({ key: 'custom-' + Date.now(), name, url, custom: true });
  saveCustomEngines(engines);
  searchEngines.value = [...builtinEngines, ...engines];
  customEngineName.value = '';
  customEngineUrl.value = '';
}

function removeCustomEngine(key: string) {
  const engines = loadCustomEngines().filter((e) => e.key !== key);
  saveCustomEngines(engines);
  searchEngines.value = [...builtinEngines, ...engines];
  if (defaultEngine.value === key) setDefaultEngine('google');
}

// ── Categories ──
const editingCat = ref<Partial<Category> | null>(null);
const catFormName = ref('');

function startEditCat(cat: Category) {
  editingCat.value = { ...cat };
  catFormName.value = cat.name;
}

async function saveCat() {
  if (!catFormName.value.trim()) return;
  const name = catFormName.value.trim();
  if (editingCat.value?.id) {
    await store.editCategory(editingCat.value.id, { name });
  } else {
    await store.addCategory({ name, sortOrder: store.categories.length });
  }
  editingCat.value = null;
  catFormName.value = '';
}

async function onDeleteCat(id: string) {
  if (confirm('确定删除此分类？')) await store.removeCategory(id);
}

// ── Import/Export ──
async function doExport() {
  const blob = await store.exportData();
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'ss-panel-export.json';
  a.click();
  URL.revokeObjectURL(url);
}

async function doImport(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  await store.importData(file);
  window.location.reload();
}

onMounted(() => {
  store.loadData();
  store.fetchMe();
});
</script>

<style scoped>
.settings-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.5);
  z-index: 200;
  display: flex;
  align-items: center;
  justify-content: center;
}
.settings-shell {
  width: 90vw;
  height: 90vh;
  background: #f5f6fa;
  border-radius: 16px;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  box-shadow: 0 16px 64px rgba(0, 0, 0, 0.2);
}
.settings-topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 24px;
  background: white;
  border-bottom: 1px solid #eee;
  flex-shrink: 0;
}
.settings-title { font-size: 18px; font-weight: 700; color: #1a73e8; }
.close-btn {
  width: 36px; height: 36px;
  border: none;
  background: none;
  border-radius: 50%;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #666;
}
.close-btn:hover { background: #f0f0f0; }
.settings-body {
  display: flex;
  flex: 1;
  overflow: hidden;
}
.settings-content {
  flex: 1;
  padding: 24px;
  overflow-y: auto;
}
.content-panel {
  background: white;
  border-radius: 10px;
  padding: 20px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.05);
}
.content-panel h2 { font-size: 16px; font-weight: 600; margin: 0 0 16px; }
.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 16px;
}
.panel-header h2 { margin: 0; }
.setting-group { margin-bottom: 20px; }
.setting-label { display: block; font-size: 14px; font-weight: 500; color: #333; margin-bottom: 8px; }
.setting-group input,
.setting-group select {
  width: 100%;
  max-width: 400px;
  padding: 8px 12px;
  border: 1px solid #ddd;
  border-radius: 8px;
  font-size: 14px;
}
.btn-primary {
  padding: 8px 16px;
  border: none;
  border-radius: 8px;
  background: #1a73e8;
  color: white;
  font-size: 13px;
  cursor: pointer;
}
.btn-primary:hover { background: #1557b0; }
.btn-secondary {
  padding: 8px 16px;
  border: 1px solid #ddd;
  border-radius: 8px;
  background: white;
  font-size: 13px;
  cursor: pointer;
}
.btn-link { background: none; border: none; color: #1a73e8; font-size: 13px; cursor: pointer; }
.btn-link.danger { color: #e74c3c; }
.btn-row { display: flex; gap: 8px; }
.import-label { display: inline-block; cursor: pointer; }
.table-wrap {
  border: 1px solid #e8eaed;
  border-radius: 8px;
  overflow: hidden;
  margin-bottom: 12px;
}
.table-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 16px;
  border-bottom: 1px solid #eee;
  font-size: 14px;
}
.table-row:last-child { border-bottom: none; }
.row-actions { display: flex; gap: 12px; }
.inline-form { display: flex; gap: 8px; }
.inline-form input {
  flex: 1;
  padding: 8px 12px;
  border: 1px solid #ddd;
  border-radius: 8px;
  font-size: 14px;
}
.empty-hint { padding: 16px; color: #999; font-size: 13px; text-align: center; }
.engine-list { border: 1px solid #e8eaed; border-radius: 8px; overflow: hidden; }
.engine-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 16px;
  border-bottom: 1px solid #eee;
  font-size: 14px;
  cursor: pointer;
}
.engine-row:last-child { border-bottom: none; }
.engine-row:hover { background: #f8f9fa; }
.engine-row.selected { background: #e8f0fe; }
.engine-name { font-weight: 500; min-width: 100px; }
.engine-url-hint { color: #999; font-size: 12px; flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.default-tag {
  padding: 2px 8px;
  border-radius: 8px;
  background: #e6f4ea;
  color: #1e8e3e;
  font-size: 11px;
  flex-shrink: 0;
}
</style>
