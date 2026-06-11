import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import type { NavItem, Category, Settings, DataSourceCapabilities, AuthState, LoginResponse, MeResponse, CaptchaData, ChromeBookmarkImportResult } from './types';
import type { DataSource } from './datasource/interface';
import { LocalDataSource } from './datasource/local';
import { RemoteDataSource } from './datasource/remote';
import { createAuthRequester } from './authRequest';
import { clearBookmarkItems } from '@/utils/clearBookmarks';
import { planChromeBookmarkImport, type ChromeBookmarkNode } from '@/utils/chromeBookmarks';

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

const AUTH_KEY = 'ss-panel-auth';

function loadAuth(): AuthState {
  const raw = localStorage.getItem(AUTH_KEY);
  if (raw) {
    try {
      return {
        token: null,
        refreshToken: null,
        expiresAt: null,
        username: null,
        role: null,
        ...JSON.parse(raw),
      };
    } catch { /* ignore */ }
  }
  return { token: null, refreshToken: null, expiresAt: null, username: null, role: null };
}

function saveAuth(a: AuthState) {
  localStorage.setItem(AUTH_KEY, JSON.stringify(a));
}

export const useStore = defineStore('main', () => {
  const items = ref<NavItem[]>([]);
  const categories = ref<Category[]>([]);
  const searchQuery = ref('');
  const settings = ref<Settings>(loadSettings());
  const capabilities = ref<DataSourceCapabilities>({ auth: false, importExport: true });
  const syncStatus = ref<'synced' | 'pending' | 'error' | 'offline'>('synced');

  // --- Auth ---
  const auth = ref<AuthState>(loadAuth());
  const isLoggedIn = computed(() => !!auth.value.token);
  const isAdmin = computed(() => auth.value.role === 'admin');

  let ds: DataSource;
  let authFetchImpl = createAuthFetcher();

  function clearAuth() {
    auth.value = { token: null, refreshToken: null, expiresAt: null, username: null, role: null };
    saveAuth(auth.value);
    ds = initDataSource();
  }

  function createAuthFetcher() {
    return createAuthRequester({
      baseUrl: settings.value.backendUrl,
      getAuth: () => auth.value,
      setAuth: (next) => {
        auth.value = next;
        saveAuth(auth.value);
      },
      clearAuth,
    });
  }

  function initDataSource(): DataSource {
    if (settings.value.dataSource === 'remote' && settings.value.backendUrl && auth.value.token) {
      return new RemoteDataSource(settings.value.backendUrl, authFetch);
    }
    return new LocalDataSource();
  }

  function authFetch(path: string, init?: RequestInit): Promise<Response> {
    return authFetchImpl(path, init);
  }

  ds = initDataSource();

  async function loadData() {
    try {
      const [allItems, allCats] = await Promise.all([
        ds.listItems(),
        ds.listCategories(),
      ]);
      items.value = allItems;
      categories.value = allCats;
      capabilities.value = await ds.capabilities();
    } catch (e: any) {
      // If server returns 401, token is expired — clear auth so login form shows
      if (e?.message?.includes('401') || e?.message?.includes('Unauthorized') || e?.message?.includes('unauthorized')) {
        clearAuth();
      }
      items.value = [];
      categories.value = [];
    }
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
    return created;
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
    // Re-sort in-memory array so computed category groups match the new order
    items.value.sort((a, b) => a.sortOrder - b.sortOrder);
  }

  // --- Category actions ---
  async function addCategory(c: Omit<Category, 'id'>) {
    const created = await ds.createCategory(c);
    categories.value.push(created);
    return created;
  }

  async function editCategory(id: string, patch: Partial<Category>) {
    const updated = await ds.updateCategory(id, patch);
    const idx = categories.value.findIndex((c) => c.id === id);
    if (idx !== -1) categories.value[idx] = updated;
  }

  async function reorderCategories(orders: { id: string; sortOrder: number }[]) {
    await ds.reorderCategories(orders);
    for (const { id, sortOrder } of orders) {
      const cat = categories.value.find((c) => c.id === id);
      if (cat) cat.sortOrder = sortOrder;
    }
    categories.value.sort((a, b) => a.sortOrder - b.sortOrder);
  }

  async function removeCategory(id: string) {
    await ds.deleteCategory(id);
    categories.value = categories.value.filter((c) => c.id !== id);
  }

  // --- Settings ---
  async function updateSettings(patch: Partial<Settings>) {
    Object.assign(settings.value, patch);
    saveSettings(settings.value);
    authFetchImpl = createAuthFetcher();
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

  async function clearBookmarks(): Promise<number> {
    const count = await clearBookmarkItems(items.value, (id) => ds.deleteItem(id));
    if (count > 0) {
      items.value = [];
    }
    return count;
  }

  function categoryKey(name: string) {
    return name.trim().toLowerCase();
  }

  async function importChromeBookmarks(): Promise<ChromeBookmarkImportResult> {
    if (typeof chrome === 'undefined' || !chrome.bookmarks?.getTree) {
      throw new Error('当前环境不支持读取 Chrome 书签，请确认扩展已授予书签权限');
    }

    const tree = await chrome.bookmarks.getTree();
    const plan = planChromeBookmarkImport(tree as ChromeBookmarkNode[], {
      categories: categories.value,
      items: items.value,
    });

    const categoryByName = new Map(categories.value.map((category) => [categoryKey(category.name), category]));
    for (const category of plan.categoriesToCreate) {
      const created = await addCategory(category);
      categoryByName.set(categoryKey(created.name), created);
    }

    let importedItems = 0;
    for (const item of plan.itemsToCreate) {
      const category = item.categoryName ? categoryByName.get(categoryKey(item.categoryName)) : undefined;
      await addItem({
        title: item.title,
        url: item.url,
        categoryId: category?.id,
        sortOrder: items.value.length,
      });
      importedItems += 1;
    }

    return {
      createdCategories: plan.categoriesToCreate.length,
      importedItems,
      skippedDuplicates: plan.skippedDuplicates,
    };
  }

  // --- Auth actions ---
  async function fetchCaptcha(): Promise<CaptchaData> {
    const res = await fetch(`${settings.value.backendUrl}/api/auth/captcha`);
    if (!res.ok) throw new Error('Failed to fetch captcha');
    return res.json();
  }

  async function login(username: string, password: string, captchaId?: string, captchaCode?: string): Promise<void> {
    const body: Record<string, string> = { username, password };
    if (captchaId && captchaCode) {
      body.captcha_id = captchaId;
      body.captcha_code = captchaCode;
    }
    const res = await fetch(`${settings.value.backendUrl}/api/auth/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    });
    if (!res.ok) {
      const err = await res.json().catch(() => ({}));
      throw new Error(err.error || 'Login failed');
    }
    const data: LoginResponse = await res.json();
    auth.value = {
      token: data.token,
      refreshToken: data.refreshToken,
      expiresAt: data.expiresAt,
      username,
      role: data.role,
    };
    saveAuth(auth.value);
    // Switch to remote datasource
    settings.value.dataSource = 'remote';
    saveSettings(settings.value);
    authFetchImpl = createAuthFetcher();
    ds = initDataSource();
  }

  async function fetchMe(): Promise<void> {
    if (!auth.value.token) return;
    try {
      const res = await authFetch('/api/auth/me');
      if (res.ok) {
        const me: MeResponse = await res.json();
        auth.value.username = me.username;
        auth.value.role = me.role;
        saveAuth(auth.value);
      }
    } catch { /* offline */ }
  }

  async function changePassword(oldPassword: string, newPassword: string): Promise<void> {
    if (!auth.value.token) throw new Error('未登录');
    const res = await authFetch('/api/auth/password', {
      method: 'PUT',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({ old_password: oldPassword, new_password: newPassword }),
    });
    if (!res.ok) {
      const err = await res.json().catch(() => ({}));
      throw new Error(err.error || '修改密码失败');
    }
  }

  function logout() {
    auth.value = { token: null, refreshToken: null, expiresAt: null, username: null, role: null };
    saveAuth(auth.value);
    settings.value.dataSource = 'local';
    saveSettings(settings.value);
    authFetchImpl = createAuthFetcher();
    ds = initDataSource();
  }

  return {
    items, categories, searchQuery, settings, capabilities, syncStatus,
    filteredItems, itemsByCategory,
    loadData, addItem, editItem, removeItem, reorder,
    addCategory, editCategory, removeCategory, reorderCategories,
    updateSettings, exportData, importData, importChromeBookmarks, clearBookmarks,
    auth, isLoggedIn, isAdmin,
    login, logout, fetchMe, fetchCaptcha, changePassword, authFetch,
  };
});
