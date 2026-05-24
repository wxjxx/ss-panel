<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>图标库</h2>
        <p class="panel-desc">管理书签图标，支持自动缓存和自定义上传</p>
      </div>
      <label class="btn-primary upload-label">
        + 上传图标
        <input type="file" accept="image/*" hidden @change="onUpload" />
      </label>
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

onMounted(fetchIcons);
</script>

<style scoped>
.content-panel { background: white; border-radius: 10px; padding: 20px; box-shadow: 0 1px 3px rgba(0,0,0,0.05); }
.panel-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px; }
.panel-header h2 { font-size: 16px; font-weight: 600; margin: 0; }
.panel-desc { font-size: 12px; color: #999; margin: 2px 0 0; }
.btn-primary {
  padding: 8px 16px; border: none; border-radius: 8px;
  background: #1a73e8; color: white; font-size: 13px; cursor: pointer;
}
.upload-label { display: inline-block; cursor: pointer; }
.empty-hint { text-align: center; color: #999; padding: 32px 0; font-size: 14px; }
.error-hint { text-align: center; color: #e74c3c; padding: 32px 0; font-size: 14px; }
.icon-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 10px; }
.icon-card {
  border: 1px solid #eee; border-radius: 10px;
  padding: 12px; text-align: center;
}
.icon-thumb { width: 40px; height: 40px; object-fit: contain; margin-bottom: 6px; }
.icon-meta { font-size: 11px; }
.icon-domain { color: #999; display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.btn-link { background: none; border: none; padding: 2px 0; cursor: pointer; font-size: 11px; }
.btn-link.danger { color: #e74c3c; }
</style>
