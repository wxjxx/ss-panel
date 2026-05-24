<template>
  <div class="settings-shell">
    <header class="settings-topbar">
      <span class="settings-logo" title="返回导航页" @click="goHome">SS Panel</span>
      <span class="settings-badge">管理后台</span>
      <div class="settings-topbar-right">
        <span class="connection-dot" :class="store.syncStatus"></span>
        <span class="connection-text">{{ store.auth.username || '离线' }}</span>
      </div>
    </header>

    <div class="settings-body">
      <Sidebar :activeKey="section" @select="section = $event" />

      <main class="settings-content">
        <div class="breadcrumb">设置 / {{ sectionTitle }}</div>

        <!-- Categories -->
        <section v-if="section === 'categories'" class="content-panel">
          <div class="panel-header">
            <div>
              <h2>分类管理</h2>
              <p class="panel-desc">管理导航分类</p>
            </div>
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
          </div>
          <div v-if="editingCat !== null" class="inline-form">
            <input v-model="catFormName" placeholder="分类名称" @keyup.enter="saveCat" />
            <button class="btn-primary" @click="saveCat">{{ editingCat.id ? '更新' : '创建' }}</button>
            <button class="btn-secondary" @click="editingCat = null">取消</button>
          </div>
        </section>

        <!-- Icons -->
        <IconLibrary v-else-if="section === 'icons'" />

        <!-- Background -->
        <BackgroundSettings v-else-if="section === 'background'" />

        <!-- Search engine settings -->
        <section v-else-if="section === 'search'" class="content-panel">
          <div class="panel-header">
            <div>
              <h2>搜索引擎</h2>
              <p class="panel-desc">配置默认搜索引擎，支持自定义</p>
            </div>
          </div>

          <div class="setting-group">
            <label class="setting-label">默认搜索引擎</label>
            <div class="engine-list">
              <div v-for="eng in searchEngines" :key="eng.key"
                class="engine-row"
                :class="{ selected: eng.key === defaultEngine }"
                @click="setDefaultEngine(eng.key)"
              >
                <span class="engine-name">{{ eng.name }}</span>
                <span class="engine-url-hint">{{ eng.url }}…</span>
                <span v-if="eng.key === defaultEngine" class="default-tag">默认</span>
                <button v-if="eng.custom" class="btn-link danger" @click.stop="removeCustomEngine(eng.key)">删除</button>
              </div>
            </div>
          </div>

          <div class="setting-group">
            <label class="setting-label">添加自定义搜索引擎</label>
            <div class="inline-form">
              <input v-model="customEngineName" placeholder="引擎名称" />
              <input v-model="customEngineUrl" placeholder="搜索 URL，用 {q} 代替查询词" @keyup.enter="addCustomEngine" />
              <button class="btn-primary" @click="addCustomEngine">添加</button>
            </div>
            <p class="form-hint">示例：https://www.example.com/search?q={q}</p>
          </div>
        </section>

        <!-- Data management -->
        <section v-else-if="section === 'data'" class="content-panel">
          <div class="panel-header">
            <div>
              <h2>数据管理</h2>
              <p class="panel-desc">导出或导入书签数据</p>
            </div>
          </div>
          <div class="btn-row">
            <button class="btn-primary" @click="doExport">导出 JSON</button>
            <label class="btn-primary import-label">
              导入 JSON
              <input type="file" accept=".json" hidden @change="doImport" />
            </label>
          </div>
        </section>

        <!-- User management (admin only) -->
        <UserManagement v-else-if="section === 'users'" />

        <!-- Fallback -->
        <div v-else class="content-panel">
          <h2>{{ sectionTitle }}</h2>
        </div>
      </main>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref, computed } from 'vue';
import { useStore } from '@/core/store';
import type { Category } from '@/core/types';
import Sidebar from '@/ui/Sidebar.vue';
import UserManagement from './UserManagement.vue';
import IconLibrary from './IconLibrary.vue';
import BackgroundSettings from './BackgroundSettings.vue';

const store = useStore();
const section = ref('categories');

const sectionTitles: Record<string, string> = {
  categories: '分类管理',
  icons: '图标库',
  background: '背景设置',
  search: '搜索引擎',
  data: '数据管理',
  users: '用户管理',
};
const sectionTitle = computed(() => sectionTitles[section.value] || section.value);

onMounted(() => {
  store.loadData();
  store.fetchMe();
});

// Search engine management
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
  try {
    return JSON.parse(localStorage.getItem(CUSTOM_ENGINES_KEY) || '[]');
  } catch { return []; }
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
  url = url.replace('{q}', ''); // Store base URL, query gets appended
  const key = 'custom-' + Date.now();
  const engines = loadCustomEngines();
  engines.push({ key, name, url, custom: true });
  saveCustomEngines(engines);
  searchEngines.value = [...builtinEngines, ...engines];
  customEngineName.value = '';
  customEngineUrl.value = '';
}

function removeCustomEngine(key: string) {
  const engines = loadCustomEngines().filter((e) => e.key !== key);
  saveCustomEngines(engines);
  searchEngines.value = [...builtinEngines, ...engines];
  if (defaultEngine.value === key) {
    setDefaultEngine('google');
  }
}

// Category management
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
  if (confirm('确定删除此分类？')) {
    await store.removeCategory(id);
  }
}

// Import/Export
async function doExport() {
  const blob = await store.exportData();
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'ss-panel-export.json';
  a.click();
  URL.revokeObjectURL(url);
}

function goHome() {
  window.close();
}

async function doImport(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  await store.importData(file);
  window.location.reload();
}
</script>

<style scoped>
.settings-shell {
  height: 100vh;
  display: flex;
  flex-direction: column;
  background: #f5f6fa;
}
.settings-topbar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 24px;
  background: white;
  border-bottom: 1px solid #eee;
}
.settings-logo { font-size: 18px; font-weight: 700; color: #1a73e8; cursor: pointer; }
.settings-logo:hover { text-decoration: underline; }
.settings-badge { font-size: 12px; color: #999; }
.settings-topbar-right {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  color: #666;
}
.connection-dot {
  width: 8px; height: 8px;
  border-radius: 50%; background: #2ecc71;
}
.connection-dot.offline { background: #ccc; }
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
.breadcrumb { font-size: 12px; color: #999; margin-bottom: 16px; }
.content-panel {
  background: white;
  border-radius: 10px;
  padding: 20px;
  box-shadow: 0 1px 3px rgba(0,0,0,0.05);
}
.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 16px;
}
.panel-header h2 { font-size: 16px; font-weight: 600; margin: 0; }
.panel-desc { font-size: 12px; color: #999; margin: 2px 0 0; }
.btn-primary {
  padding: 8px 16px; border: none; border-radius: 8px;
  background: #1a73e8; color: white; font-size: 13px; cursor: pointer;
}
.btn-primary:hover { background: #1557b0; }
.btn-secondary {
  padding: 8px 16px; border: 1px solid #ddd; border-radius: 8px;
  background: white; font-size: 13px; cursor: pointer;
}
.btn-link { background: none; border: none; color: #1a73e8; font-size: 13px; cursor: pointer; }
.btn-link.danger { color: #e74c3c; }
.btn-row { display: flex; gap: 8px; }
.import-label { display: inline-block; cursor: pointer; }
.table-wrap {
  border: 1px solid #e8eaed; border-radius: 8px; overflow: hidden;
}
.table-row {
  display: flex; justify-content: space-between; align-items: center;
  padding: 10px 16px; border-bottom: 1px solid #eee; font-size: 14px;
}
.table-row:last-child { border-bottom: none; }
.row-actions { display: flex; gap: 12px; }
.inline-form { margin-top: 12px; display: flex; gap: 8px; }
.inline-form input {
  flex: 1; padding: 8px 12px; border: 1px solid #ddd;
  border-radius: 8px; font-size: 14px;
}
.setting-group { margin-bottom: 20px; }
.setting-label { display: block; font-size: 14px; font-weight: 500; color: #333; margin-bottom: 8px; }
.engine-list { border: 1px solid #e8eaed; border-radius: 8px; overflow: hidden; }
.engine-row {
  display: flex; align-items: center; gap: 12px;
  padding: 10px 16px; border-bottom: 1px solid #eee; font-size: 14px; cursor: pointer;
}
.engine-row:last-child { border-bottom: none; }
.engine-row:hover { background: #f8f9fa; }
.engine-row.selected { background: #e8f0fe; }
.engine-name { font-weight: 500; min-width: 100px; }
.engine-url-hint { color: #999; font-size: 12px; flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.default-tag { padding: 2px 8px; border-radius: 8px; background: #e6f4ea; color: #1e8e3e; font-size: 11px; flex-shrink: 0; }
.form-hint { font-size: 12px; color: #999; margin-top: 4px; }
</style>
