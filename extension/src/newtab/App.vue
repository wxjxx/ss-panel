<template>
  <div class="app">
    <header class="top-bar">
      <SearchBar v-model="store.searchQuery" />
      <div class="top-actions">
        <button class="icon-btn" title="Settings" @click="openSettings">⚙️</button>
      </div>
    </header>

    <template v-if="store.categories.length === 0 && store.items.length === 0">
      <div class="empty-state">
        <p>No bookmarks yet.</p>
        <p>Click the button below to add your first bookmark.</p>
        <button class="btn-primary" @click="openAddDialog()">Add Bookmark</button>
      </div>
    </template>

    <template v-else>
      <CategorySection
        v-if="uncategorizedItems.length"
        name="Uncategorized"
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

<script setup lang="ts">
import { onMounted, ref, computed } from 'vue';
import { useStore } from '@/core/store';
import type { NavItem } from '@/core/types';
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

onMounted(() => {
  store.loadData();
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
  if (confirm('Delete this bookmark?')) {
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
</style>
