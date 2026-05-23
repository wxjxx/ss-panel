<template>
  <div class="settings-page">
    <h1>Settings</h1>

    <section class="settings-section">
      <h2>Categories</h2>
      <ul class="cat-list">
        <li v-for="cat in store.categories" :key="cat.id" class="cat-row">
          <span>{{ cat.name }}</span>
          <div>
            <button @click="startEditCat(cat)">Edit</button>
            <button @click="onDeleteCat(cat.id)">Delete</button>
          </div>
        </li>
      </ul>
      <div v-if="editingCat !== null" class="cat-form">
        <input v-model="catFormName" placeholder="Category name" />
        <button @click="saveCat">{{ editingCat.id ? 'Update' : 'Create' }}</button>
        <button @click="editingCat = null">Cancel</button>
      </div>
      <button v-else @click="editingCat = {}">+ New Category</button>
    </section>

    <section class="settings-section">
      <h2>Backend Sync</h2>
      <div class="field">
        <label>Backend URL</label>
        <input v-model="backendUrl" placeholder="http://localhost:3000" />
      </div>
      <div class="field">
        <label>Auth Token</label>
        <input v-model="token" type="password" placeholder="JWT token" />
      </div>
      <button @click="connectBackend">Connect</button>
      <p v-if="statusMsg">{{ statusMsg }}</p>
    </section>

    <section class="settings-section">
      <h2>Data</h2>
      <button @click="doExport">Export (JSON)</button>
      <label class="import-btn">
        Import (JSON)
        <input type="file" accept=".json" hidden @change="doImport" />
      </label>
    </section>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { useStore } from '@/core/store';
import type { Category } from '@/core/types';

const store = useStore();

onMounted(() => {
  store.loadData();
});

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
  if (confirm('Delete this category?')) {
    await store.removeCategory(id);
  }
}

// Backend connection
const backendUrl = ref(store.settings.backendUrl);
const token = ref(store.settings.token);
const statusMsg = ref('');

async function connectBackend() {
  await store.updateSettings({ backendUrl: backendUrl.value, token: token.value, dataSource: 'remote' });
  statusMsg.value = 'Connected!';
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

async function doImport(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  await store.importData(file);
  window.location.reload();
}
</script>

<style scoped>
.settings-page {
  max-width: 640px; margin: 0 auto; padding: 24px;
}
h1 { margin-bottom: 24px; }
h2 { font-size: 16px; margin-bottom: 12px; }
.settings-section {
  margin-bottom: 32px;
  padding: 16px;
  background: #f9f9f9;
  border-radius: 12px;
}
.cat-list { list-style: none; padding: 0; }
.cat-row {
  display: flex; justify-content: space-between;
  align-items: center; padding: 8px 0;
  border-bottom: 1px solid #eee;
}
.cat-form { margin-top: 8px; display: flex; gap: 8px; }
.field { margin-bottom: 12px; }
.field label { display: block; font-size: 13px; color: #666; margin-bottom: 4px; }
.field input {
  width: 100%; padding: 8px 12px;
  border: 1px solid #ddd; border-radius: 8px;
  font-size: 14px; box-sizing: border-box;
}
button {
  padding: 8px 16px; border: none;
  border-radius: 8px; cursor: pointer;
  font-size: 14px; background: #1a73e8; color: white;
}
button:hover { background: #1557b0; }
.import-btn {
  display: inline-block; padding: 8px 16px;
  background: #1a73e8; color: white;
  border-radius: 8px; cursor: pointer;
  font-size: 14px; margin-left: 8px;
}
</style>
