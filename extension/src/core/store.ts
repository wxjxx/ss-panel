import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import type { NavItem, Category, Settings, DataSourceCapabilities } from './types';
import type { DataSource } from './datasource/interface';
import { LocalDataSource } from './datasource/local';
import { RemoteDataSource } from './datasource/remote';

const SETTINGS_KEY = 'ss-panel-settings';

function loadSettings(): Settings {
  const raw = localStorage.getItem(SETTINGS_KEY);
  if (raw) {
    try { return JSON.parse(raw); } catch { /* ignore */ }
  }
  return { backendUrl: '', token: '', dataSource: 'local' };
}

function saveSettings(s: Settings) {
  localStorage.setItem(SETTINGS_KEY, JSON.stringify(s));
}

export const useStore = defineStore('main', () => {
  const items = ref<NavItem[]>([]);
  const categories = ref<Category[]>([]);
  const searchQuery = ref('');
  const settings = ref<Settings>(loadSettings());
  const capabilities = ref<DataSourceCapabilities>({ auth: false, importExport: true });
  const syncStatus = ref<'synced' | 'pending' | 'error' | 'offline'>('synced');

  let ds: DataSource;

  function initDataSource(): DataSource {
    if (settings.value.dataSource === 'remote' && settings.value.backendUrl) {
      return new RemoteDataSource(settings.value.backendUrl, () => settings.value.token);
    }
    return new LocalDataSource();
  }

  ds = initDataSource();

  async function loadData() {
    const [allItems, allCats] = await Promise.all([
      ds.listItems(),
      ds.listCategories(),
    ]);
    items.value = allItems;
    categories.value = allCats;
    capabilities.value = await ds.capabilities();
  }

  const filteredItems = computed(() => {
    if (!searchQuery.value) return items.value;
    const q = searchQuery.value.toLowerCase();
    return items.value.filter(
      (item) =>
        item.title.toLowerCase().includes(q) ||
        item.url.toLowerCase().includes(q)
    );
  });

  const itemsByCategory = computed(() => {
    const grouped = new Map<string, NavItem[]>();

    for (const cat of categories.value) {
      grouped.set(cat.id, []);
    }
    grouped.set('__uncategorized__', []);

    for (const item of filteredItems.value) {
      const key = item.categoryId || '__uncategorized__';
      if (!grouped.has(key)) {
        grouped.set(key, []);
      }
      grouped.get(key)!.push(item);
    }

    return grouped;
  });

  // --- Item actions ---
  async function addItem(item: Omit<NavItem, 'id' | 'createdAt' | 'updatedAt'>) {
    const created = await ds.createItem(item);
    items.value.push(created);
  }

  async function editItem(id: string, patch: Partial<NavItem>) {
    const updated = await ds.updateItem(id, patch);
    const idx = items.value.findIndex((i) => i.id === id);
    if (idx !== -1) items.value[idx] = updated;
  }

  async function removeItem(id: string) {
    await ds.deleteItem(id);
    items.value = items.value.filter((i) => i.id !== id);
  }

  async function reorder(orders: { id: string; sortOrder: number }[]) {
    await ds.reorderItems(orders);
    for (const { id, sortOrder } of orders) {
      const item = items.value.find((i) => i.id === id);
      if (item) item.sortOrder = sortOrder;
    }
  }

  // --- Category actions ---
  async function addCategory(c: Omit<Category, 'id'>) {
    const created = await ds.createCategory(c);
    categories.value.push(created);
  }

  async function editCategory(id: string, patch: Partial<Category>) {
    const updated = await ds.updateCategory(id, patch);
    const idx = categories.value.findIndex((c) => c.id === id);
    if (idx !== -1) categories.value[idx] = updated;
  }

  async function removeCategory(id: string) {
    await ds.deleteCategory(id);
    categories.value = categories.value.filter((c) => c.id !== id);
  }

  // --- Settings ---
  async function updateSettings(patch: Partial<Settings>) {
    Object.assign(settings.value, patch);
    saveSettings(settings.value);
    ds = initDataSource();
    await loadData();
  }

  // --- Import/Export ---
  async function exportData(): Promise<Blob> {
    return ds.exportAll();
  }

  async function importData(data: Blob) {
    await ds.importAll(data);
    await loadData();
  }

  return {
    items, categories, searchQuery, settings, capabilities, syncStatus,
    filteredItems, itemsByCategory,
    loadData, addItem, editItem, removeItem, reorder,
    addCategory, editCategory, removeCategory,
    updateSettings, exportData, importData,
  };
});
