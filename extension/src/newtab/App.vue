<template>
  <div class="app">
    <LoginForm v-if="!store.isLoggedIn" />
    <template v-else>
      <header class="top-bar">
      <SearchBar v-model="store.searchQuery" />
      <div class="top-actions">
        <button class="icon-btn" title="设置" @click="openSettings">⚙️</button>
          <div class="user-avatar" :title="store.auth.username ?? ''">{{ firstChar }}</div>
        </div>
      </header>

    <div class="content-glass">
    <template v-if="store.categories.length === 0 && store.items.length === 0">
      <div class="empty-state">
        <p>暂无书签。</p>
        <p>点击下方按钮添加第一个书签。</p>
        <button class="btn-primary" @click="openAddDialog()">添加书签</button>
      </div>
    </template>

    <template v-else>
      <CategorySection
        v-if="uncategorizedItems.length"
        name="未分类"
        :items="uncategorizedItems"
        @add="openAddDialog()"
        @edit="openEditDialog"
        @delete="onDeleteItem"
      />

      <CategorySection
        v-for="cat in store.categories"
        :key="cat.id"
        :name="cat.name"
        :items="store.itemsByCategory.get(cat.id) ?? []"
        @add="openAddDialog(cat.id)"
        @edit="openEditDialog"
        @delete="onDeleteItem"
      />
    </template>

    <EditDialog
      :visible="dialogVisible"
      :item="editingItem"
      :category-id="newItemCategoryId"
      :categories="store.categories"
      @save="onSaveItem"
      @close="dialogVisible = false"
    />
    </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref, computed } from 'vue';
import { useStore } from '@/core/store';
import type { NavItem, BackgroundSettings } from '@/core/types';
import { PRESET_BACKGROUNDS } from '@/core/types';
import LoginForm from '@/ui/LoginForm.vue';
import SearchBar from '@/ui/SearchBar.vue';
import CategorySection from '@/ui/CategorySection.vue';
import EditDialog from '@/ui/EditDialog.vue';

const store = useStore();

const dialogVisible = ref(false);
const editingItem = ref<NavItem | null>(null);
const newItemCategoryId = ref<string | undefined>(undefined);

const uncategorizedItems = computed(() =>
  store.itemsByCategory.get('__uncategorized__') ?? []
);

const firstChar = computed(() => store.auth.username?.charAt(0).toUpperCase() ?? '?');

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

  // Apply glass effect CSS variables
  if (bg.glassEffect) {
    root.style.setProperty('--glass-blur', '12px');
    root.style.setProperty('--glass-bg', 'rgba(255, 255, 255, 0.25)');
    root.style.setProperty('--glass-border', 'rgba(255, 255, 255, 0.3)');
  }

  // Apply background
  if (bg.type === 'preset' && bg.presetId) {
    const preset = PRESET_BACKGROUNDS.find((p) => p.id === bg.presetId);
    if (preset) {
      document.body.style.background = preset.css;
      document.body.style.backgroundAttachment = 'fixed';
    }
  } else if (bg.type === 'custom' && bg.customDataUrl) {
    let url = bg.customDataUrl;
    if (!url.startsWith('data:') && !url.startsWith('http')) {
      // Relative path from server — prepend backend URL
      const backend = store.settings.backendUrl || '';
      url = backend ? `${backend}${url}` : url;
    }
    document.body.style.background = `url(${url}) center/cover fixed`;
  } else {
    document.body.style.background = '';
  }

  if (bg.opacity !== undefined) {
    root.style.setProperty('--bg-opacity', String(bg.opacity));
  }
}

onMounted(() => {
  store.loadData();
  applyBackground();
});

function openSettings() {
  chrome.runtime.openOptionsPage?.();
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

async function onSaveItem(data: { title: string; url: string; icon?: string; categoryId?: string }) {
  if (editingItem.value) {
    await store.editItem(editingItem.value.id, data);
  } else {
    await store.addItem({
      title: data.title,
      url: data.url,
      icon: data.icon,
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
* { margin: 0; padding: 0; box-sizing: border-box; }
body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  background: #fff;
  color: #333;
}
.app {
  max-width: 960px;
  margin: 0 auto;
  padding: 24px;
}
.top-bar {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 32px;
}
.top-bar > .search-bar { flex: 1; }
.top-actions { display: flex; gap: 8px; }
.icon-btn {
  width: 40px; height: 40px;
  border: none; background: #f5f5f5;
  border-radius: 10px; cursor: pointer;
  font-size: 18px; display: flex;
  align-items: center; justify-content: center;
}
.icon-btn:hover { background: #e8e8e8; }
.user-avatar {
  width: 36px; height: 36px;
  border-radius: 50%;
  background: #1a73e8; color: white;
  display: flex; align-items: center; justify-content: center;
  font-size: 14px; font-weight: 600; cursor: pointer;
}
.empty-state {
  text-align: center; padding: 80px 0; color: #999;
}
.empty-state p { margin-bottom: 8px; }
.btn-primary {
  margin-top: 16px; padding: 10px 24px;
  background: #1a73e8; color: white;
  border: none; border-radius: 10px;
  font-size: 14px; cursor: pointer;
}
.btn-primary:hover { background: #1557b0; }
.content-glass {
  background: var(--glass-bg, rgba(255, 255, 255, 1));
  backdrop-filter: blur(var(--glass-blur, 0px));
  -webkit-backdrop-filter: blur(var(--glass-blur, 0px));
  border-radius: 16px;
  border: 1px solid var(--glass-border, transparent);
  padding: 20px;
  margin-top: 8px;
}
</style>
