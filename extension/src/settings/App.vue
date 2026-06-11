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
            <label class="setting-label">主题</label>
            <select v-model="localTheme" @change="saveTheme">
              <option value="auto">跟随系统</option>
              <option value="light">浅色</option>
              <option value="dark">深色</option>
            </select>
          </div>
        </section>

        <!-- Categories -->
        <section v-else-if="section === 'categories'" class="content-panel">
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
            <button class="btn-primary" :disabled="chromeImporting" @click="doChromeImport">
              {{ chromeImporting ? '导入中...' : '导入 Chrome 书签' }}
            </button>
            <button class="btn-danger" :disabled="clearingBookmarks" @click="doClearBookmarks">
              {{ clearingBookmarks ? '清空中...' : '清空书签' }}
            </button>
          </div>
          <p v-if="chromeImportMsg" class="setting-hint" :class="chromeImportMsgType === 'ok' ? 'msg-ok' : 'msg-err'">
            {{ chromeImportMsg }}
          </p>
          <p v-if="clearBookmarksMsg" class="setting-hint" :class="clearBookmarksMsgType === 'ok' ? 'msg-ok' : 'msg-err'">
            {{ clearBookmarksMsg }}
          </p>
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
  data: '数据管理',
  users: '用户管理',
};
const sectionTitle = computed(() => sectionTitles[section.value] || section.value);

onMounted(() => {
  store.loadData();
  store.fetchMe();
});

// ── General ──
const TITLE_KEY = 'ss-panel-title';
const panelTitle = ref(localStorage.getItem(TITLE_KEY) || 'SS Panel');

function saveTitle() {
  localStorage.setItem(TITLE_KEY, panelTitle.value || 'SS Panel');
  window.dispatchEvent(new StorageEvent('storage', { key: TITLE_KEY }));
}

const localBackendUrl = ref(store.settings.backendUrl);
const localDataSource = ref(store.settings.dataSource);

async function saveBackend() {
  await store.updateSettings({ backendUrl: localBackendUrl.value, dataSource: localDataSource.value as 'local' | 'remote' });
}

// ── Theme ──
const THEME_KEY = 'ss-panel-theme';
const localTheme = ref(localStorage.getItem(THEME_KEY) || 'auto');

function saveTheme() {
  localStorage.setItem(THEME_KEY, localTheme.value);
  const resolved = localTheme.value === 'auto'
    ? (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light')
    : localTheme.value;
  document.documentElement.dataset.theme = resolved;
  window.dispatchEvent(new StorageEvent('storage', { key: THEME_KEY }));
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
const chromeImporting = ref(false);
const chromeImportMsg = ref('');
const chromeImportMsgType = ref<'ok' | 'err'>('ok');
const clearingBookmarks = ref(false);
const clearBookmarksMsg = ref('');
const clearBookmarksMsgType = ref<'ok' | 'err'>('ok');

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

async function doChromeImport() {
  chromeImporting.value = true;
  chromeImportMsg.value = '';
  try {
    const result = await store.importChromeBookmarks();
    chromeImportMsgType.value = 'ok';
    chromeImportMsg.value = `导入完成：新增 ${result.importedItems} 个书签，新增 ${result.createdCategories} 个分类，跳过 ${result.skippedDuplicates} 个重复项`;
  } catch (e: any) {
    chromeImportMsgType.value = 'err';
    chromeImportMsg.value = e.message || '导入 Chrome 书签失败';
  } finally {
    chromeImporting.value = false;
  }
}

async function doClearBookmarks() {
  if (!confirm('确定清空所有书签？分类、图标、背景和设置会保留，此操作不可恢复。')) return;
  clearingBookmarks.value = true;
  clearBookmarksMsg.value = '';
  try {
    const count = await store.clearBookmarks();
    clearBookmarksMsgType.value = 'ok';
    clearBookmarksMsg.value = `已清空 ${count} 个书签，分类已保留`;
  } catch (e: any) {
    clearBookmarksMsgType.value = 'err';
    clearBookmarksMsg.value = e.message || '清空书签失败';
  } finally {
    clearingBookmarks.value = false;
  }
}
</script>

<style scoped>
.settings-shell {
  height: 100vh;
  display: flex;
  flex-direction: column;
  background: var(--surface-shell);
}
.settings-topbar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 24px;
  background: var(--surface-base);
  border-bottom: 1px solid var(--border-subtle);
}
.settings-logo { font-size: 18px; font-weight: 700; color: var(--accent); cursor: pointer; }
.settings-logo:hover { text-decoration: underline; }
.settings-badge { font-size: 12px; color: var(--text-hint); }
.settings-topbar-right {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  color: var(--text-muted);
}
.connection-dot {
  width: 8px; height: 8px;
  border-radius: 50%; background: var(--success);
}
.connection-dot.offline { background: var(--border-default); }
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
.breadcrumb { font-size: 12px; color: var(--text-hint); margin-bottom: 16px; }
.content-panel {
  background: var(--surface-base);
  border-radius: var(--radius-lg);
  padding: 20px;
  box-shadow: var(--shadow-md);
}
.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 16px;
}
.panel-header h2 { font-size: 16px; font-weight: 600; margin: 0; }
.panel-desc { font-size: 12px; color: var(--text-hint); margin: 2px 0 0; }
.btn-primary {
  padding: 8px 16px; border: none; border-radius: var(--radius-md);
  background: var(--accent); color: var(--text-inverse); font-size: 13px; cursor: pointer;
}
.btn-primary:hover { background: var(--accent-hover); }
.btn-danger {
  padding: 8px 16px; border: none; border-radius: var(--radius-md);
  background: var(--danger); color: var(--text-inverse); font-size: 13px; cursor: pointer;
}
.btn-danger:hover { filter: brightness(0.95); }
.btn-danger:disabled { opacity: 0.6; cursor: not-allowed; }
.btn-secondary {
  padding: 8px 16px; border: 1px solid var(--border-default); border-radius: var(--radius-md);
  background: var(--surface-base); font-size: 13px; cursor: pointer;
}
.btn-link { background: none; border: none; color: var(--accent); font-size: 13px; cursor: pointer; }
.btn-link.danger { color: var(--danger); }
.btn-row { display: flex; gap: 8px; }
.import-label { display: inline-block; cursor: pointer; }
.setting-hint { font-size: 12px; color: var(--text-hint); margin-top: 8px; }
.setting-hint.msg-ok { color: var(--success-text); }
.setting-hint.msg-err { color: var(--danger); }
.table-wrap {
  border: 1px solid var(--border-strong); border-radius: var(--radius-md); overflow: hidden;
}
.table-row {
  display: flex; justify-content: space-between; align-items: center;
  padding: 10px 16px; border-bottom: 1px solid var(--border-subtle); font-size: 14px;
}
.table-row:last-child { border-bottom: none; }
.row-actions { display: flex; gap: 12px; }
.inline-form { margin-top: 12px; display: flex; gap: 8px; }
.inline-form input {
  flex: 1; padding: 8px 12px; border: 1px solid var(--border-default);
  border-radius: var(--radius-md); font-size: 14px;
}
.setting-group { margin-bottom: 20px; }
.setting-label { display: block; font-size: 14px; font-weight: 500; color: var(--text-primary); margin-bottom: 8px; }
.engine-list { border: 1px solid var(--border-strong); border-radius: var(--radius-md); overflow: hidden; }
.engine-row {
  display: flex; align-items: center; gap: 12px;
  padding: 10px 16px; border-bottom: 1px solid var(--border-subtle); font-size: 14px; cursor: pointer;
}
.engine-row:last-child { border-bottom: none; }
.engine-row:hover { background: var(--surface-subtle); }
.engine-row.selected { background: var(--accent-light); }
.engine-name { font-weight: 500; min-width: 100px; }
.engine-url-hint { color: var(--text-hint); font-size: 12px; flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.default-tag { padding: 2px 8px; border-radius: var(--radius-md); background: var(--success-bg); color: var(--success-text); font-size: 11px; flex-shrink: 0; }
.form-hint { font-size: 12px; color: var(--text-hint); margin-top: 4px; }
</style>
