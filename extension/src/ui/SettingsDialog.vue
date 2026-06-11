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
              <label class="setting-label">一行最多单位数</label>
              <select v-model="maxColumns" @change="saveMaxColumns">
                <option :value="8">8</option>
                <option :value="12">12</option>
                <option :value="16">16</option>
                <option :value="20">20</option>
                <option :value="24">24</option>
              </select>
              <p class="setting-hint">每个分类设置书签数列，占位数 = 书签数列。一行满后自动换行。</p>
            </div>
            <div class="setting-group">
              <label class="setting-label">主题</label>
              <select v-model="localTheme" @change="saveTheme">
                <option value="auto">跟随系统</option>
                <option value="light">浅色</option>
                <option value="dark">深色</option>
              </select>
            </div>
            <div class="setting-group">
              <label class="setting-label">书签打开方式</label>
              <select v-model="localOpenInNewTab" @change="saveOpenInNewTab">
                <option :value="false">当前页面打开</option>
                <option :value="true">新标签页打开</option>
              </select>
            </div>
          </section>

          <!-- Account -->
          <section v-if="section === 'account'" class="content-panel">
            <h2>修改密码</h2>
            <div class="setting-group">
              <label class="setting-label">原密码</label>
              <input v-model="pwOld" type="password" placeholder="请输入原密码" />
            </div>
            <div class="setting-group">
              <label class="setting-label">新密码</label>
              <input v-model="pwNew" type="password" placeholder="至少6位" />
            </div>
            <div class="setting-group">
              <label class="setting-label">确认新密码</label>
              <input v-model="pwConfirm" type="password" placeholder="再次输入新密码" />
            </div>
            <div class="setting-group">
              <button class="btn-primary" :disabled="pwSaving" @click="onChangePassword">
                {{ pwSaving ? '修改中...' : '修改密码' }}
              </button>
              <p v-if="pwMsg" class="setting-hint" :class="pwMsgType === 'ok' ? 'msg-ok' : 'msg-err'">{{ pwMsg }}</p>
            </div>
          </section>

          <!-- Categories -->
          <section v-if="section === 'categories'" class="content-panel">
            <div class="panel-header">
              <h2>分类管理</h2>
              <button v-if="editingCat === null" class="btn-primary" @click="editingCat = {}">+ 新建分类</button>
            </div>
            <div class="table-wrap">
              <div
                v-for="(cat, idx) in store.categories"
                :key="cat.id"
                class="table-row"
                :class="{ 'drag-over': dragOverIndex === idx, dragging: dragIndex === idx }"
                draggable="true"
                @dragstart="onDragStart(idx, $event)"
                @dragover.prevent="onDragOver(idx)"
                @dragleave="onDragLeave"
                @drop="onDrop(idx, $event)"
                @dragend="onDragEnd"
              >
                <span class="drag-handle material-symbols-outlined">drag_indicator</span>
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
              <select v-model="catFormTileColumns">
                <option :value="undefined">自适应</option>
                <option v-for="n in 14" :key="n" :value="n + 2">{{ n + 2 }}个</option>
              </select>
              <select v-model="catFormTileSize">
                <option value="small">小尺寸</option>
                <option value="large">大尺寸</option>
              </select>
              <button class="btn-primary" @click="saveCat">{{ editingCat.id ? '更新' : '创建' }}</button>
              <button class="btn-secondary" @click="editingCat = null">取消</button>
            </div>
          </section>

          <!-- Icons -->
          <IconLibrary v-if="section === 'icons'" />

          <!-- Background -->
          <BackgroundSettings v-if="section === 'background'" />

          <!-- Data -->
          <section v-if="section === 'data'" class="content-panel">
            <h2>数据管理</h2>
            <div class="btn-row">
              <button class="btn-primary" @click="doExport">导出 JSON</button>
              <label class="btn-primary import-label">
                导入 JSON
                <input type="file" accept=".json,.sun-panel.json" hidden @change="doImport" />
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
import { convertSunPanelToSSPanel } from '@/utils/sunPanelConverter';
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

// ── Max Columns ──
const MAX_COLUMNS_KEY = 'ss-panel-max-columns';
const maxColumns = ref(parseInt(localStorage.getItem(MAX_COLUMNS_KEY) || '16', 10));

function saveMaxColumns() {
  localStorage.setItem(MAX_COLUMNS_KEY, String(maxColumns.value));
  window.dispatchEvent(new StorageEvent('storage', { key: MAX_COLUMNS_KEY }));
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

// ── Open In New Tab ──
const localOpenInNewTab = ref(store.settings.openInNewTab ?? false);

function saveOpenInNewTab() {
  store.settings.openInNewTab = localOpenInNewTab.value;
  localStorage.setItem('ss-panel-settings', JSON.stringify(store.settings));
}

// ── Password Change ──
const pwOld = ref('');
const pwNew = ref('');
const pwConfirm = ref('');
const pwSaving = ref(false);
const pwMsg = ref('');
const pwMsgType = ref<'ok' | 'err'>('ok');

async function onChangePassword() {
  pwMsg.value = '';
  if (!pwOld.value) { pwMsg.value = '请输入原密码'; pwMsgType.value = 'err'; return; }
  if (pwNew.value.length < 6) { pwMsg.value = '新密码至少6位'; pwMsgType.value = 'err'; return; }
  if (pwNew.value !== pwConfirm.value) { pwMsg.value = '两次输入的密码不一致'; pwMsgType.value = 'err'; return; }

  pwSaving.value = true;
  try {
    await store.changePassword(pwOld.value, pwNew.value);
    pwMsg.value = '密码修改成功';
    pwMsgType.value = 'ok';
    pwOld.value = '';
    pwNew.value = '';
    pwConfirm.value = '';
  } catch (e: any) {
    pwMsg.value = e.message || '修改失败';
    pwMsgType.value = 'err';
  }
  pwSaving.value = false;
}

// ── Categories ──
const editingCat = ref<Partial<Category> | null>(null);
const catFormName = ref('');
const catFormTileColumns = ref<number | undefined>(undefined);
const catFormTileSize = ref<'small' | 'large'>('small');
const dragIndex = ref<number | null>(null);
const dragOverIndex = ref<number | null>(null);

function startEditCat(cat: Category) {
  editingCat.value = { ...cat };
  catFormName.value = cat.name;
  catFormTileColumns.value = cat.tileColumns;
  catFormTileSize.value = cat.tileSize || 'small';
}

async function saveCat() {
  if (!catFormName.value.trim()) return;
  const name = catFormName.value.trim();
  const tileSize = catFormTileSize.value === 'large' ? 'large' : undefined;
  if (editingCat.value?.id) {
    await store.editCategory(editingCat.value.id, { name, tileColumns: catFormTileColumns.value, tileSize });
  } else {
    await store.addCategory({ name, sortOrder: store.categories.length, tileColumns: catFormTileColumns.value, tileSize });
  }
  editingCat.value = null;
  catFormName.value = '';
  catFormTileColumns.value = undefined;
  catFormTileSize.value = 'small';
}

async function onDeleteCat(id: string) {
  if (confirm('确定删除此分类？')) await store.removeCategory(id);
}

// ── Drag & Drop reorder ──
function onDragStart(idx: number, e: DragEvent) {
  dragIndex.value = idx;
  if (e.dataTransfer) {
    e.dataTransfer.effectAllowed = 'move';
    e.dataTransfer.setData('text/plain', String(idx));
  }
}

function onDragOver(idx: number) {
  if (dragIndex.value === null || dragIndex.value === idx) {
    dragOverIndex.value = null;
    return;
  }
  dragOverIndex.value = idx;
}

function onDragLeave() {
  dragOverIndex.value = null;
}

function onDrop(idx: number, e: DragEvent) {
  e.preventDefault();
  if (dragIndex.value === null || dragIndex.value === idx) return;

  const cats = [...store.categories];
  const [removed] = cats.splice(dragIndex.value, 1);
  cats.splice(idx, 0, removed);

  const orders = cats.map((c, i) => ({ id: c.id, sortOrder: i }));
  store.reorderCategories(orders);
  dragIndex.value = null;
  dragOverIndex.value = null;
}

function onDragEnd() {
  dragIndex.value = null;
  dragOverIndex.value = null;
}

// ── Import/Export ──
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

async function doImport(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  if (file.name.endsWith('.sun-panel.json')) {
    const text = await file.text();
    const raw = JSON.parse(text);
    const converted = convertSunPanelToSSPanel(raw);
    const json = JSON.stringify(converted);
    await store.importData(new Blob([json], { type: 'application/json' }));
  } else {
    await store.importData(file);
  }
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

onMounted(() => {
  store.loadData();
  store.fetchMe();
});
</script>

<style scoped>
.settings-overlay {
  position: fixed;
  inset: 0;
  background: var(--surface-overlay);
  backdrop-filter: blur(6px);
  -webkit-backdrop-filter: blur(6px);
  z-index: 200;
  display: flex;
  align-items: center;
  justify-content: center;
}

.settings-shell {
  width: 90vw;
  height: 90vh;
  background: var(--glass-bg-stronger);
  backdrop-filter: blur(28px) saturate(140%);
  -webkit-backdrop-filter: blur(28px) saturate(140%);
  border: 1px solid var(--glass-border-strong);
  border-radius: var(--radius-xl);
  overflow: hidden;
  display: flex;
  flex-direction: column;
  box-shadow: var(--shadow-modal);
}

.settings-topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 24px;
  background: var(--glass-bg);
  border-bottom: 1px solid var(--glass-border);
  flex-shrink: 0;
}

.settings-title { font-size: 18px; font-weight: 700; color: var(--accent); }

.close-btn {
  width: 36px; height: 36px;
  border: none;
  background: none;
  border-radius: 50%;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--text-muted);
  transition: background 0.2s;
}

.close-btn:hover { background: var(--glass-bg-hover); }

.settings-body {
  display: flex;
  flex: 1;
  overflow: hidden;
  background: var(--glass-bg);
}

.settings-content {
  flex: 1;
  padding: 24px;
  overflow-y: auto;
}

.content-panel {
  background: var(--glass-bg-strong);
  backdrop-filter: blur(16px);
  -webkit-backdrop-filter: blur(16px);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  padding: 20px;
  box-shadow: var(--shadow-sm);
}

.content-panel h2 { font-size: 16px; font-weight: 600; margin: 0 0 16px; color: var(--text-primary); }

.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 16px;
}

.panel-header h2 { margin: 0; }

.setting-group { margin-bottom: 20px; }

.setting-label { display: block; font-size: 14px; font-weight: 500; color: var(--text-primary); margin-bottom: 8px; }

.setting-hint { font-size: 12px; color: var(--text-hint); margin-top: 6px; }
.setting-hint.msg-ok { color: var(--success-text); }
.setting-hint.msg-err { color: var(--danger); }

.setting-group input,
.setting-group select {
  width: 100%;
  max-width: 400px;
  padding: 8px 12px;
  background: var(--glass-bg);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  font-size: 14px;
  color: var(--text-primary);
  outline: none;
  transition: border-color 0.2s;
}

.setting-group input:focus,
.setting-group select:focus {
  border-color: var(--accent);
}

.btn-primary {
  padding: 8px 16px;
  border: none;
  border-radius: var(--radius-md);
  background: var(--accent-gradient);
  color: var(--text-inverse);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-primary:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(0, 74, 224, 0.3);
}

.btn-primary:active {
  transform: translateY(0) scale(0.97);
}

.btn-danger {
  padding: 8px 16px;
  border: none;
  border-radius: var(--radius-md);
  background: var(--danger);
  color: var(--text-inverse);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-danger:hover {
  filter: brightness(0.95);
}

.btn-danger:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.btn-secondary {
  padding: 8px 16px;
  border: 1px solid var(--glass-border-strong);
  border-radius: var(--radius-md);
  background: var(--glass-bg);
  color: var(--text-secondary);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.2s, transform 0.15s;
}

.btn-secondary:hover { background: var(--glass-bg-hover); }

.btn-secondary:active { transform: scale(0.97); }

.btn-link { background: none; border: none; color: var(--accent); font-size: 13px; cursor: pointer; }

.btn-link.danger { color: var(--danger); }

.btn-row { display: flex; gap: 8px; }

.import-label { display: inline-block; cursor: pointer; }

.table-wrap {
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  overflow: hidden;
  margin-bottom: 12px;
}

.table-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 16px;
  border-bottom: 1px solid var(--border-subtle);
  font-size: 14px;
  color: var(--text-primary);
  transition: background 0.15s;
  cursor: default;
  background: transparent;
}

.table-row:last-child { border-bottom: none; }

.table-row:hover { background: var(--glass-bg); }

.table-row.dragging { opacity: 0.4; }

.table-row.drag-over { background: var(--accent-light); border-bottom-color: var(--accent); }

.drag-handle {
  margin-right: 10px;
  color: var(--text-hint);
  font-size: 20px;
  cursor: grab;
  user-select: none;
}

.drag-handle:active { cursor: grabbing; }

.row-actions { display: flex; gap: 12px; }

.inline-form { display: flex; gap: 8px; align-items: center; }

.inline-form input,
.inline-form select {
  padding: 8px 12px;
  background: var(--glass-bg);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  font-size: 14px;
  color: var(--text-primary);
  outline: none;
}

.inline-form input { flex: 1; }

.inline-form input:focus,
.inline-form select:focus {
  border-color: var(--accent);
}

.empty-hint { padding: 16px; color: var(--text-hint); font-size: 13px; text-align: center; }

.engine-list { border: 1px solid var(--border-default); border-radius: var(--radius-md); overflow: hidden; }

.engine-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 16px;
  border-bottom: 1px solid var(--border-subtle);
  font-size: 14px;
  cursor: pointer;
  background: transparent;
  transition: background 0.15s;
}

.engine-row:last-child { border-bottom: none; }

.engine-row:hover { background: var(--glass-bg); }

.engine-row.selected { background: var(--accent-light); }

.engine-name { font-weight: 500; min-width: 100px; }

.engine-url-hint { color: var(--text-hint); font-size: 12px; flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

.default-tag {
  padding: 2px 8px;
  border-radius: var(--radius-md);
  background: var(--success-bg);
  color: var(--success-text);
  font-size: 11px;
  flex-shrink: 0;
}

@media (prefers-reduced-transparency: reduce) {
  .settings-overlay { backdrop-filter: none; }
  .settings-shell {
    background: var(--surface-shell);
    backdrop-filter: none;
    border-color: var(--border-subtle);
  }
  .settings-topbar { background: var(--surface-base); }
  .settings-body { background: transparent; }
  .content-panel {
    background: var(--surface-base);
    backdrop-filter: none;
    border-color: var(--border-subtle);
  }
  .setting-group input,
  .setting-group select,
  .inline-form input,
  .inline-form select {
    background: var(--surface-base);
    border-color: var(--border-default);
  }
  .table-row { background: transparent; }
  .table-row:hover { background: var(--surface-hover); }
}
</style>
