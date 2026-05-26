<template>
  <div class="app-root">
    <LoginForm v-if="!store.isLoggedIn" />
    <template v-else>
      <!-- Fixed Topbar -->
      <header class="topbar">
        <h1 class="topbar-title">{{ panelTitle }}</h1>
        <div class="topbar-actions">
          <button class="topbar-pill" @click="openBookmarks">
            <span class="material-symbols-outlined">star</span> 书签
          </button>
          <button class="topbar-pill" @click="openHistory">
            <span class="material-symbols-outlined">history</span> 历史记录
          </button>
          <button class="icon-btn" title="设置" @click="openSettings">
            <span class="material-symbols-outlined">settings</span>
          </button>
        </div>
      </header>

      <!-- Main Content -->
      <div class="content">
        <!-- Greeting -->
        <section class="greeting">
          <h2 class="greeting-text">{{ greeting }} <span class="greeting-emoji">🌊</span></h2>
        </section>

        <!-- Search -->
        <div class="search-wrapper">
          <SearchBar v-model="store.searchQuery" />
        </div>

        <!-- Empty State -->
        <div v-if="store.categories.length === 0 && store.items.length === 0" class="empty-state">
          <p>暂无书签。</p>
          <p>点击下方按钮添加第一个书签。</p>
          <button class="btn-primary" @click="openAddDialog()">添加书签</button>
        </div>

        <!-- Bento Grid -->
        <div v-else class="bento-grid" :style="bentoGridStyle">
          <div
            v-if="uncategorizedItems.length"
            :style="{ gridColumn: `span ${categorySpan(DEFAULT_TILE)}` }"
            class="category-wrapper"
          >
            <CategorySection
              icon="category"
              color="#64748b"
              :name="'未分类'"
              :items="uncategorizedItems"
              :tile-columns="DEFAULT_TILE"
              tile-size="small"
              @add="openAddDialog()"
              @edit="openEditDialog"
              @delete="onDeleteItem"
            />
          </div>

          <div
            v-for="cat in store.categories"
            :key="cat.id"
            :style="{ gridColumn: `span ${categorySpan(cat)}` }"
            class="category-wrapper"
          >
            <CategorySection
              icon="folder"
              :color="categoryColor(cat.name)"
              :name="cat.name"
              :items="store.itemsByCategory.get(cat.id) ?? []"
              :tile-columns="categorySpan(cat)"
              :tile-size="cat.tileSize || 'small'"
              @add="openAddDialog(cat.id)"
              @edit="openEditDialog"
              @delete="onDeleteItem"
            />
          </div>
        </div>

      </div>

      <!-- Edit Dialog -->
      <EditDialog
        :visible="dialogVisible"
        :item="editingItem"
        :category-id="newItemCategoryId"
        :categories="store.categories"
        @save="onSaveItem"
        @close="dialogVisible = false"
      />

      <!-- Settings Dialog -->
      <SettingsDialog v-if="showSettings" @close="showSettings = false" />
    </template>
  </div>
</template>

<script setup lang="ts">
import { onMounted, onUnmounted, ref, computed } from 'vue';
import { useStore } from '@/core/store';
import type { NavItem, BackgroundSettings } from '@/core/types';
import { PRESET_BACKGROUNDS } from '@/core/types';
import LoginForm from '@/ui/LoginForm.vue';
import SearchBar from '@/ui/SearchBar.vue';
import CategorySection from '@/ui/CategorySection.vue';
import EditDialog from '@/ui/EditDialog.vue';
import SettingsDialog from '@/ui/SettingsDialog.vue';
import { OverlayScrollbars } from 'overlayscrollbars';
import 'overlayscrollbars/overlayscrollbars.css';

const store = useStore();

const showSettings = ref(false);
const dialogVisible = ref(false);
const editingItem = ref<NavItem | null>(null);
const newItemCategoryId = ref<string | undefined>(undefined);

const uncategorizedItems = computed(() =>
  store.itemsByCategory.get('__uncategorized__') ?? []
);

const TITLE_KEY = 'ss-panel-title';
const MAX_COLUMNS_KEY = 'ss-panel-max-columns';
const DEFAULT_TILE = 4;

const panelTitle = ref(localStorage.getItem(TITLE_KEY) || 'SS Panel');
const maxColumns = ref(parseInt(localStorage.getItem(MAX_COLUMNS_KEY) || '16', 10));

function onStorageChange(e: StorageEvent) {
  if (e.key === TITLE_KEY) {
    panelTitle.value = e.newValue || 'SS Panel';
  }
  if (e.key === MAX_COLUMNS_KEY) {
    maxColumns.value = parseInt(e.newValue || '16', 10);
  }
}

const bentoGridStyle = computed(() => ({
  gridTemplateColumns: `repeat(${maxColumns.value}, 1fr)`,
}));

function categorySpan(catOrTile: any): number {
  if (typeof catOrTile === 'number') return catOrTile;
  return catOrTile?.tileColumns || DEFAULT_TILE;
}

const greeting = computed(() => {
  const h = new Date().getHours();
  if (h < 6) return '夜深了';
  if (h < 9) return '早上好';
  if (h < 12) return '上午好';
  if (h < 14) return '中午好';
  if (h < 18) return '下午好';
  return '晚上好';
});

const CATEGORY_COLORS = ['#6366f1', '#0891b2', '#0ea5e9', '#f59e0b', '#10b981', '#f43f5e', '#8b5cf6', '#06b6d4'];
function categoryColor(name: string): string {
  let hash = 0;
  for (let i = 0; i < name.length; i++) hash = name.charCodeAt(i) + ((hash << 5) - hash);
  return CATEGORY_COLORS[Math.abs(hash) % CATEGORY_COLORS.length];
}

const BG_KEY = 'ss-panel-background';

function applyBackground() {
  const root = document.documentElement;
  const raw = localStorage.getItem(BG_KEY);
  if (!raw) return;
  let bg: BackgroundSettings;
  try {
    bg = JSON.parse(raw);
  } catch {
    return;
  }

  if (bg.glassEffect) {
    root.style.setProperty('--glass-blur', '12px');
    root.style.setProperty('--glass-bg', 'rgba(255, 255, 255, 0.25)');
    root.style.setProperty('--glass-border', 'rgba(255, 255, 255, 0.3)');
  }

  if (bg.type === 'preset' && bg.presetId) {
    const preset = PRESET_BACKGROUNDS.find((p) => p.id === bg.presetId);
    if (preset) {
      document.body.style.background = preset.css;
      document.body.style.backgroundAttachment = 'fixed';
      document.body.classList.add('has-custom-bg');
    }
  } else if (bg.type === 'custom' && bg.customDataUrl) {
    let url = bg.customDataUrl;
    if (!url.startsWith('data:') && !url.startsWith('http')) {
      const backend = store.settings.backendUrl || '';
      url = backend ? `${backend}${url}` : url;
    }
    document.body.style.background = `url(${url}) center/cover fixed`;
    document.body.classList.add('has-custom-bg');
  } else {
    document.body.style.background = '';
    document.body.classList.remove('has-custom-bg');
  }

  if (bg.opacity !== undefined) {
    root.style.setProperty('--bg-opacity', String(bg.opacity));
  }
}

let osInstance: ReturnType<typeof OverlayScrollbars> | null = null;

onMounted(() => {
  store.loadData();
  applyBackground();
  window.addEventListener('storage', onStorageChange);
  osInstance = OverlayScrollbars(document.body, {
    scrollbars: {
      theme: 'os-theme-light',
      autoHide: 'leave',
      autoHideDelay: 800,
    },
  });
});

onUnmounted(() => {
  window.removeEventListener('storage', onStorageChange);
  osInstance?.destroy();
});

function openSettings() {
  showSettings.value = true;
}

function openBookmarks() {
  chrome.tabs.update({ url: 'chrome://bookmarks/' });
}

function openHistory() {
  chrome.tabs.update({ url: 'chrome://history/' });
}

function openAddDialog(categoryId?: string) {
  editingItem.value = null;
  newItemCategoryId.value = categoryId;
  dialogVisible.value = true;
}

function openEditDialog(id: string) {
  const item = store.items.find((i) => i.id === id);
  if (item) {
    editingItem.value = item;
    newItemCategoryId.value = undefined;
    dialogVisible.value = true;
  }
}

async function onSaveItem(data: { title: string; url: string; icon?: string; description?: string; categoryId?: string }) {
  if (editingItem.value) {
    await store.editItem(editingItem.value.id, data);
  } else {
    await store.addItem({
      title: data.title,
      url: data.url,
      icon: data.icon,
      description: data.description,
      categoryId: data.categoryId,
      sortOrder: store.items.length,
    });
  }
  dialogVisible.value = false;
}

async function onDeleteItem(id: string) {
  if (confirm('确定删除此书签？')) {
    await store.removeItem(id);
  }
}
</script>

<style>
/* ── Global Reset & Defaults ── */
* { margin: 0; padding: 0; box-sizing: border-box; }

body {
  font-family: 'Hanken Grotesk', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  background: linear-gradient(135deg, #0ea5e9 0%, #38bdf8 30%, #0c4a6e 100%);
  background-attachment: fixed;
  color: #1a1c1e;
  min-height: 100vh;
  overflow-x: hidden;
}

/* Ocean depth overlay */
body::before {
  content: '';
  position: fixed;
  inset: 0;
  background: url('https://lh3.googleusercontent.com/aida-public/AB6AXuAaDnQU-ZOJZbjf007bet7cxZNmdGeU6irNzjytY_ihU09uRtXq8Ap0K6JdIkB2NBBst_NIT0_A1K3YBcnWtbwEAd3Leq9IYr-z7658D3Scmi2g8PnWCnG8Zm1S61JO9vhRNhhVUE5DO-ZXS71RGWiI6KHisfBfBmLcFsJe0YrYScJ3dNvOS2B93RUoBnldPUIQmN7GzEcABRvD7cBks8aEw0m3k_TUeUxbAr9gXcvH_TDL3j508SCF_3EMjW7818GFwtPGfe68GI5N') center/cover no-repeat;
  z-index: -2;
}

body::after {
  content: '';
  position: fixed;
  inset: 0;
  background: linear-gradient(180deg, rgba(255,255,255,0.1) 0%, rgba(46,101,255,0.08) 100%);
  mix-blend-mode: overlay;
  pointer-events: none;
  z-index: -1;
}

body.has-custom-bg::before,
body.has-custom-bg::after {
  display: none;
}

/* ── App Root ── */
.app-root {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
}

/* ── Topbar ── */
.topbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 1rem 2rem;
  background: rgba(249, 249, 252, 0.2);
  backdrop-filter: blur(24px);
  -webkit-backdrop-filter: blur(24px);
  border-bottom: 1px solid rgba(255, 255, 255, 0.2);
  box-shadow: 0 1px 4px rgba(0,0,0,0.04);
}

.topbar-title {
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 20px;
  font-weight: 600;
  color: #004ae0;
  letter-spacing: -0.01em;
}

.topbar-actions {
  display: flex;
  align-items: center;
  gap: 12px;
}

.icon-btn {
  width: 40px; height: 40px;
  border: none;
  background: transparent;
  border-radius: 50%;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #004ae0;
  transition: background 0.2s;
}

.icon-btn:hover {
  background: rgba(255, 255, 255, 0.2);
}

.icon-btn .material-symbols-outlined {
  font-size: 22px;
}

.topbar-pill {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 0.35rem 0.75rem;
  border: 1px solid rgba(255, 255, 255, 0.2);
  border-radius: 9999px;
  background: rgba(255, 255, 255, 0.25);
  backdrop-filter: blur(24px);
  -webkit-backdrop-filter: blur(24px);
  color: #434655;
  font-family: 'Hanken Grotesk', sans-serif;
  font-size: 13px;
  cursor: pointer;
  transition: all 0.2s;
}

.topbar-pill:hover {
  background: rgba(255, 255, 255, 0.45);
  color: #1a1c1e;
}

.topbar-pill .material-symbols-outlined {
  font-size: 16px;
}

/* ── Content ── */
.content {
  flex: 1;
  padding: 2rem 2rem 6rem;
  max-width: 1280px;
  margin: 0 auto;
  width: 100%;
}

/* ── Greeting ── */
.greeting {
  text-align: center;
  margin-bottom: 2.5rem;
}

.greeting-text {
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 36px;
  font-weight: 700;
  line-height: 44px;
  color: #1a1c1e;
  text-shadow: 0 2px 4px rgba(0,0,0,0.06);
}

.greeting-emoji {
  font-size: 36px;
  vertical-align: middle;
}

/* ── Search Wrapper ── */
.search-wrapper {
  max-width: 720px;
  margin: 0 auto 2rem;
}

/* ── Bento Grid ── */
.bento-grid {
  position: relative;
  z-index: 1;
  display: grid;
  gap: 1.5rem;
}

/* ── Empty State ── */
.empty-state {
  text-align: center;
  padding: 5rem 0;
  color: rgba(255, 255, 255, 0.8);
}

.empty-state p {
  margin-bottom: 0.5rem;
  font-size: 16px;
}

.btn-primary {
  margin-top: 1rem;
  padding: 10px 24px;
  background: linear-gradient(135deg, #004ae0, #2f65ff);
  color: white;
  border: none;
  border-radius: 12px;
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.2s;
  font-family: 'Plus Jakarta Sans', sans-serif;
}

.btn-primary:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 16px rgba(0, 74, 224, 0.3);
}

/* ── Responsive ── */
@media (max-width: 768px) {
  .topbar {
    padding: 0.75rem 1rem;
  }
  .content {
    padding: 1.5rem 1rem 5rem;
  }
  .greeting-text {
    font-size: 24px;
    line-height: 32px;
  }
}
</style>
