<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>图标库</h2>
        <p class="panel-desc">管理书签图标，支持自动缓存和自定义上传</p>
      </div>
      <div class="header-actions">
        <button
          class="btn-secondary"
          :disabled="batchRunning"
          @click="batchFetch"
        >
          {{ batchRunning ? `获取中 ${batchDone}/${batchTotal}...` : '批量获取图标' }}
        </button>
        <label class="btn-primary upload-label">
          + 上传图标
          <input type="file" accept="image/*" hidden @change="onUpload" />
        </label>
      </div>
    </div>

    <!-- Batch progress -->
    <div v-if="batchResult" class="batch-result" :class="batchResult.level">
      {{ batchResult.message }}
    </div>

    <div v-if="loading" class="empty-hint">加载中...</div>
    <div v-else-if="errorMsg" class="error-hint">{{ errorMsg }}</div>
    <div v-else-if="icons.length === 0" class="empty-hint">暂无图标，添加书签时自动获取的图标会出现在这里</div>

    <div v-else class="icon-grid">
      <div v-for="icon in icons" :key="icon.id" class="icon-card" :title="icon.domain || '自定义'">
        <img :src="iconUrl(icon)" class="icon-thumb" />
        <div class="icon-meta">
          <span class="icon-domain">{{ icon.domain || '自定义上传' }}</span>
          <button class="btn-link danger" @click="removeIcon(icon)">删除</button>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useStore } from '@/core/store';
import { LocalDataSource } from '@/core/datasource/local';

const store = useStore();
const loading = ref(true);
const errorMsg = ref('');
const icons = ref<IconEntry[]>([]);

interface IconEntry {
  id: string;
  domain?: string;
  filePath?: string;
  file_path?: string;
  dataUrl?: string;
  isCustom?: boolean;
  is_custom?: boolean;
  createdAt?: string;
  created_at?: string;
}

function iconUrl(icon: IconEntry): string {
  const path = icon.filePath || icon.file_path;
  if (path) {
    const base = store.settings.backendUrl || '';
    return base ? `${base}${path}` : path;
  }
  if (icon.dataUrl) return icon.dataUrl;
  return '';
}

const localDs = new LocalDataSource();

async function fetchIcons() {
  loading.value = true;
  errorMsg.value = '';

  if (store.settings.dataSource === 'remote' && store.settings.backendUrl && store.auth.token) {
    try {
      const res = await fetch(`${store.settings.backendUrl}/api/icons`, {
        headers: { 'Authorization': `Bearer ${store.auth.token}` },
      });
      if (res.ok) {
        icons.value = await res.json();
      } else {
        errorMsg.value = '获取图标列表失败';
      }
    } catch {
      errorMsg.value = `无法连接到服务器 (${store.settings.backendUrl})`;
    }
  } else {
    // Local mode
    icons.value = await localDs.listIcons();
  }

  loading.value = false;
}

async function removeIcon(icon: IconEntry) {
  if (!confirm('确定删除此图标？')) return;

  if (store.settings.dataSource === 'remote' && store.auth.token) {
    try {
      const res = await fetch(`${store.settings.backendUrl}/api/icons/${icon.id}`, {
        method: 'DELETE',
        headers: { 'Authorization': `Bearer ${store.auth.token}` },
      });
      if (res.ok || res.status === 404) {
        icons.value = icons.value.filter((i) => i.id !== icon.id);
      }
    } catch { /* ignore */ }
  } else {
    await localDs.deleteIcon(icon.id);
    icons.value = icons.value.filter((i) => i.id !== icon.id);
  }
}

async function onUpload(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file || file.size > 500 * 1024) {
    alert('文件大小不能超过 500KB');
    return;
  }

  if (store.settings.dataSource === 'remote' && store.auth.token) {
    try {
      const formData = new FormData();
      formData.append('file', file);
      const res = await fetch(`${store.settings.backendUrl}/api/upload`, {
        method: 'POST',
        headers: { 'Authorization': `Bearer ${store.auth.token}` },
        body: formData,
      });
      if (res.ok) {
        await fetchIcons(); // Reload from server
      } else {
        const err = await res.json().catch(() => ({}));
        alert(err.error || '上传失败');
      }
    } catch {
      alert('上传失败，无法连接到服务器');
    }
  } else {
    // Local mode: store as data URL
    const reader = new FileReader();
    reader.onload = async () => {
      const dataUrl = reader.result as string;
      await localDs.addIcon({ dataUrl, isCustom: true });
      icons.value = await localDs.listIcons();
    };
    reader.readAsDataURL(file);
  }
}

// ── Batch favicon fetch ──
const batchRunning = ref(false);
const batchTotal = ref(0);
const batchDone = ref(0);
const batchResult = ref<{ level: string; message: string } | null>(null);

async function batchFetch() {
  if (batchRunning.value) return;
  batchRunning.value = true;
  batchResult.value = null;

  try {
    // Get items without icons
    const noIconItems = store.items.filter((item) => !item.icon);
    if (noIconItems.length === 0) {
      batchResult.value = { level: 'info', message: '所有书签都已有图标' };
      return;
    }

    // Build (domain, port, scheme) → item IDs mapping
    const domainItems = new Map<string, { hostname: string; port?: number; scheme: string; itemIds: string[] }>();
    for (const item of noIconItems) {
      try {
        const u = new URL(item.url);
        const key = `${u.protocol}//${u.host}`; // protocol + host:port
        if (!domainItems.has(key)) domainItems.set(key, { hostname: u.hostname, port: u.port ? parseInt(u.port) : undefined, scheme: u.protocol.replace(':', ''), itemIds: [] });
        domainItems.get(key)!.itemIds.push(item.id);
      } catch { /* skip invalid URLs */ }
    }

    if (domainItems.size === 0) {
      batchResult.value = { level: 'warn', message: '没有可解析的域名' };
      return;
    }

    batchTotal.value = domainItems.size;
    batchDone.value = 0;

    const base = store.settings.backendUrl;
    const token = store.auth.token;
    let updated = 0;

    for (const [, info] of domainItems) {
      const params = new URLSearchParams({ domain: info.hostname, scheme: info.scheme });
      if (info.port) params.set('port', String(info.port));
      try {
        const res = await fetch(`${base}/api/favicon?${params}`, {
          headers: { 'Authorization': `Bearer ${token}` },
        });
        if (res.ok) {
          const data = await res.json();
          if (data.icon) {
            for (const itemId of info.itemIds) {
              await store.editItem(itemId, { icon: data.icon });
              updated++;
            }
          }
        }
      } catch { /* skip failed domains */ }
      batchDone.value++;
    }

    batchResult.value = { level: 'success', message: `完成！已为 ${domainItems.size} 个域名获取图标，更新了 ${updated} 个书签` };
    await fetchIcons();
  } catch {
    batchResult.value = { level: 'error', message: '批量获取失败' };
  } finally {
    batchRunning.value = false;
  }
}

onMounted(fetchIcons);
</script>

<style scoped>
.content-panel { background: var(--surface-base); border-radius: var(--radius-lg); padding: 20px; box-shadow: var(--shadow-md); }
.panel-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px; }
.panel-header h2 { font-size: 16px; font-weight: 600; margin: 0; }
.panel-desc { font-size: 12px; color: var(--text-hint); margin: 2px 0 0; }
.header-actions { display: flex; gap: 8px; align-items: center; }
.btn-primary {
  margin: 0;
  padding: 8px 16px; border: none; border-radius: var(--radius-md);
  background: var(--accent); color: var(--text-inverse); font-size: 13px; cursor: pointer;
}
.btn-secondary {
  padding: 8px 16px; border: 1px solid var(--border-default); border-radius: var(--radius-md);
  background: var(--surface-base); color: var(--text-primary); font-size: 13px; cursor: pointer;
}
.btn-secondary:disabled { opacity: 0.6; cursor: not-allowed; }
.btn-secondary:hover:not(:disabled) { background: var(--surface-active); }
.batch-result {
  padding: 8px 14px; border-radius: var(--radius-md); font-size: 13px; margin-bottom: 12px;
}
.batch-result.info { background: var(--accent-light); color: var(--accent); }
.batch-result.success { background: var(--success-bg); color: var(--success-text); }
.batch-result.warn { background: #fef7e0; color: #f9ab00; }
.batch-result.error { background: var(--danger-bg); color: var(--danger); }
.upload-label { display: inline-flex; align-items: center; cursor: pointer; }
.empty-hint { text-align: center; color: var(--text-hint); padding: 32px 0; font-size: 14px; }
.error-hint { text-align: center; color: var(--danger); padding: 32px 0; font-size: 14px; }
.icon-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 10px; }
.icon-card {
  border: 1px solid var(--border-subtle); border-radius: var(--radius-lg);
  padding: 12px; text-align: center;
}
.icon-thumb { width: 40px; height: 40px; object-fit: contain; margin-bottom: 6px; }
.icon-meta { font-size: 11px; }
.icon-domain { color: var(--text-hint); display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.btn-link { background: none; border: none; padding: 2px 0; cursor: pointer; font-size: 11px; }
.btn-link.danger { color: var(--danger); }
</style>
