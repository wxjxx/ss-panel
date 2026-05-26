<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>背景管理</h2>
        <p class="panel-desc">管理背景图片，支持本地上传和 Bing 每日壁纸</p>
      </div>
    </div>

    <!-- Tab Switcher -->
    <div class="type-tabs">
      <button class="type-tab" :class="{ active: tab === 'local' }" @click="tab = 'local'">本地壁纸</button>
      <button class="type-tab" :class="{ active: tab === 'bing' }" @click="tab = 'bing'">在线壁纸</button>
    </div>

    <!-- ── Local Backgrounds ── -->
    <div v-if="tab === 'local'">
      <div class="setting-group" style="margin-top: 16px;">
        <div class="section-row">
          <label class="setting-label">已上传背景 ({{ backgrounds.length }})</label>
          <label class="btn-primary upload-label">
            上传背景
            <input type="file" accept="image/*" hidden @change="onUpload" />
          </label>
        </div>
        <div v-if="backgrounds.length === 0" class="empty-hint">暂无上传的背景图片</div>
        <div v-else class="bg-gallery">
          <div
            v-for="bg in backgrounds"
            :key="bg.id"
            class="bg-item"
            :class="{ active: activeBgId === bg.id }"
            :style="{ backgroundImage: `url(${bgUrl(bg.filePath)})` }"
            @click="selectBg(bg)"
          >
            <span v-if="activeBgId === bg.id" class="bg-active-tag">使用中</span>
            <button class="bg-delete-btn" title="删除" @click.stop="onDelete(bg.id)">
              <span class="material-symbols-outlined">delete</span>
            </button>
          </div>
        </div>
      </div>

      <div class="divider" />

      <!-- Preset backgrounds -->
      <div class="setting-group">
        <label class="setting-label">预设背景</label>
        <div class="preset-grid">
          <div v-for="p in PRESET_BACKGROUNDS" :key="p.id"
            class="preset-item"
            :class="{ selected: form.type === 'preset' && form.presetId === p.id }"
            :style="{ background: p.css }"
            :title="p.name"
            @click="selectPreset(p.id)"
          >
            <span class="preset-name">{{ p.name }}</span>
            <span v-if="form.type === 'preset' && form.presetId === p.id" class="preset-check">✓</span>
          </div>
        </div>
        <button v-if="form.type === 'preset' || form.type === 'custom'" class="btn-link" @click="clearBg">清除背景</button>
      </div>
    </div>

    <!-- ── Bing Wallpapers ── -->
    <div v-if="tab === 'bing'">
      <div class="setting-group" style="margin-top: 16px;">
        <div v-if="bingLoading" class="empty-hint">加载中...</div>
        <div v-else-if="bingError" class="empty-hint">{{ bingError }}</div>
        <div v-else class="bg-gallery">
          <div
            v-for="img in bingImages"
            :key="img.id"
            class="bg-item"
            :style="{ backgroundImage: `url(${img.thumbnailUrl})` }"
            :title="img.copyright"
            @click="downloadBing(img)"
          >
            <span class="bing-title">{{ img.title }}</span>
            <span v-if="bingDownloading === img.id" class="bing-downloading">下载中...</span>
          </div>
        </div>
      </div>
    </div>

    <div class="divider" />

    <!-- Effects -->
    <div class="setting-group">
      <label class="setting-label">毛玻璃效果</label>
      <div class="toggle-row">
        <span>{{ form.glassEffect ? '已开启' : '已关闭' }}</span>
        <label class="toggle-switch">
          <input type="checkbox" v-model="form.glassEffect" />
          <span class="toggle-slider"></span>
        </label>
      </div>
    </div>

    <div class="setting-group">
      <label class="setting-label">背景透明度</label>
      <div class="slider-row">
        <input type="range" min="20" max="100" v-model.number="opacityPercent" />
        <span class="slider-value">{{ opacityPercent }}%</span>
      </div>
    </div>

    <div class="setting-group">
      <button class="btn-save" @click="save">保存设置</button>
      <span v-if="saved" class="saved-hint">已保存</span>
    </div>
  </section>
</template>

<script setup lang="ts">
import { reactive, ref, computed, watch, onMounted } from 'vue';
import { useStore } from '@/core/store';
import { PRESET_BACKGROUNDS, type BackgroundSettings } from '@/core/types';

interface BackgroundInfo {
  id: string;
  filePath: string;
  createdAt: string;
}

interface BingImage {
  id: string;
  title: string;
  fullUrl: string;
  thumbnailUrl: string;
  copyright: string;
}

const store = useStore();

const BG_KEY = 'ss-panel-background';
const BG_ID_KEY = 'ss-panel-active-bg-id';

const tab = ref<'local' | 'bing'>('local');

const form = reactive<BackgroundSettings>({
  type: 'none',
  glassEffect: false,
  opacity: 1.0,
});

const opacityPercent = ref(100);
const saved = ref(false);
const backgrounds = ref<BackgroundInfo[]>([]);
const activeBgId = ref<string | null>(null);

// Bing state
const bingImages = ref<BingImage[]>([]);
const bingLoading = ref(false);
const bingError = ref('');
const bingDownloading = ref<string | null>(null);

const backend = computed(() => store.settings.backendUrl);
const token = computed(() => store.auth.token);

function headers() {
  const h: Record<string, string> = {};
  if (token.value) h['Authorization'] = `Bearer ${token.value}`;
  return h;
}

function bgUrl(filePath: string) {
  if (filePath.startsWith('data:')) return filePath;
  return backend.value ? `${backend.value}${filePath}` : filePath;
}

onMounted(async () => {
  const raw = localStorage.getItem(BG_KEY);
  if (raw) {
    try {
      const parsed = JSON.parse(raw);
      Object.assign(form, parsed);
      opacityPercent.value = Math.round((form.opacity || 1.0) * 100);
    } catch { /* ignore */ }
  }
  activeBgId.value = localStorage.getItem(BG_ID_KEY);

  if (backend.value && token.value) {
    try {
      const res = await fetch(`${backend.value}/api/backgrounds`, { headers: headers() });
      if (res.ok) backgrounds.value = await res.json();
    } catch { /* offline */ }
  }
});

// ── Local ──

function save() {
  form.opacity = opacityPercent.value / 100;
  localStorage.setItem(BG_KEY, JSON.stringify({ ...form }));
  if (activeBgId.value) {
    localStorage.setItem(BG_ID_KEY, activeBgId.value);
  } else {
    localStorage.removeItem(BG_ID_KEY);
  }
  saved.value = true;
  setTimeout(() => { saved.value = false; }, 2000);
}

function selectBg(bg: BackgroundInfo) {
  form.type = 'custom';
  form.customDataUrl = bg.filePath;
  activeBgId.value = bg.id;
  save();
}

function selectPreset(id: string) {
  form.type = 'preset';
  form.presetId = id;
  form.customDataUrl = undefined;
  activeBgId.value = null;
  save();
}

function clearBg() {
  form.type = 'none';
  form.presetId = undefined;
  form.customDataUrl = undefined;
  activeBgId.value = null;
  save();
}

async function onUpload(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  if (file.size > 10 * 1024 * 1024) {
    alert('图片大小不能超过 10MB');
    return;
  }

  if (backend.value && token.value) {
    try {
      const formData = new FormData();
      formData.append('file', file);
      const res = await fetch(`${backend.value}/api/backgrounds`, {
        method: 'POST',
        headers: headers(),
        body: formData,
      });
      if (res.ok) {
        const bg: BackgroundInfo = await res.json();
        backgrounds.value.unshift(bg);
        selectBg(bg);
      } else {
        const err = await res.json().catch(() => ({}));
        alert(err.error || '上传失败');
      }
    } catch {
      alert('上传失败，无法连接到服务器');
    }
  } else {
    const reader = new FileReader();
    reader.onload = () => {
      const url = reader.result as string;
      form.type = 'custom';
      form.customDataUrl = url;
      activeBgId.value = null;
      save();
    };
    reader.readAsDataURL(file);
  }
}

async function onDelete(id: string) {
  if (!confirm('确定删除此背景？')) return;
  if (!backend.value || !token.value) return;

  try {
    const res = await fetch(`${backend.value}/api/backgrounds/${id}`, {
      method: 'DELETE',
      headers: headers(),
    });
    if (res.ok) {
      backgrounds.value = backgrounds.value.filter((b) => b.id !== id);
      if (activeBgId.value === id) {
        activeBgId.value = null;
        form.type = 'none';
        form.customDataUrl = undefined;
        save();
      }
    }
  } catch {
    alert('删除失败');
  }
}

// ── Bing ──

watch(tab, (val) => {
  if (val === 'bing' && bingImages.value.length === 0 && backend.value && token.value) {
    fetchBingWallpapers();
  }
});

async function fetchBingWallpapers() {
  bingLoading.value = true;
  bingError.value = '';
  try {
    const res = await fetch(`${backend.value}/api/bing/wallpapers?n=8`, { headers: headers() });
    if (res.ok) {
      const data = await res.json();
      bingImages.value = data.images;
    } else {
      bingError.value = '获取 Bing 壁纸失败';
    }
  } catch {
    bingError.value = '无法连接服务器';
  } finally {
    bingLoading.value = false;
  }
}

async function downloadBing(img: BingImage) {
  if (!backend.value || !token.value) return;
  bingDownloading.value = img.id;

  try {
    const res = await fetch(`${backend.value}/api/bing/download`, {
      method: 'POST',
      headers: { ...headers(), 'Content-Type': 'application/json' },
      body: JSON.stringify({ fullUrl: img.fullUrl }),
    });
    if (res.ok) {
      const bg: BackgroundInfo = await res.json();
      backgrounds.value.unshift(bg);
      // Switch to local tab and select the new background
      tab.value = 'local';
      selectBg(bg);
    } else {
      const err = await res.json().catch(() => ({}));
      alert(err.error || '下载失败');
    }
  } catch {
    alert('下载失败，无法连接服务器');
  } finally {
    bingDownloading.value = null;
  }
}
</script>

<style scoped>
.content-panel { background: var(--surface-base); border-radius: var(--radius-lg); padding: 20px; box-shadow: var(--shadow-md); }
.panel-header {
  display: flex; align-items: center; justify-content: space-between;
  margin-bottom: 12px;
}
.panel-header h2 { font-size: 16px; font-weight: 600; margin: 0; }
.panel-desc { font-size: 12px; color: var(--text-hint); margin: 2px 0 0; }
.setting-group { margin-bottom: 20px; }
.setting-label { display: block; font-size: 14px; font-weight: 500; color: var(--text-primary); margin-bottom: 8px; }
.section-row { display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px; }
.section-row .setting-label { margin-bottom: 0; }
.divider { border-top: 1px solid var(--border-subtle); margin: 20px 0; }

.type-tabs { display: flex; gap: 8px; }
.type-tab {
  padding: 6px 16px; border: 1px solid var(--border-default); border-radius: var(--radius-md);
  background: var(--surface-base); font-size: 13px; cursor: pointer;
}
.type-tab.active { border-color: var(--accent); color: var(--accent); background: var(--accent-light); }

.bg-gallery {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
  gap: 10px;
}
.bg-item {
  position: relative;
  height: 100px;
  border-radius: var(--radius-lg);
  background-size: cover;
  background-position: center;
  cursor: pointer;
  border: 2px solid transparent;
  transition: border-color 0.2s;
  overflow: hidden;
}
.bg-item:hover { border-color: var(--accent); }
.bg-item.active { border-color: var(--accent); }
.bg-active-tag {
  position: absolute; top: 4px; left: 6px;
  padding: 2px 8px; border-radius: var(--radius-sm);
  background: var(--accent); color: var(--text-inverse); font-size: 10px;
}
.bg-delete-btn {
  position: absolute; top: 4px; right: 4px;
  width: 24px; height: 24px; border: none; border-radius: 50%;
  background: rgba(0,0,0,0.35); color: white;
  display: flex; align-items: center; justify-content: center;
  cursor: pointer; opacity: 0; transition: opacity 0.2s;
}
.bg-item:hover .bg-delete-btn { opacity: 1; }
.bg-delete-btn .material-symbols-outlined { font-size: 14px; }

.bing-title {
  position: absolute; bottom: 0; left: 0; right: 0;
  padding: 6px 8px;
  background: linear-gradient(transparent, rgba(0,0,0,0.6));
  color: white; font-size: 11px; line-height: 1.3;
}
.bing-downloading {
  position: absolute; inset: 0;
  display: flex; align-items: center; justify-content: center;
  background: rgba(0,0,0,0.4); color: white; font-size: 13px;
}

.preset-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(100px, 1fr)); gap: 8px; }
.preset-item {
  height: 64px; border-radius: 10px;
  display: flex; align-items: center; justify-content: center;
  position: relative; cursor: pointer; border: 2px solid transparent;
}
.preset-item.selected { border-color: var(--accent); }
.preset-name { color: white; font-size: 12px; font-weight: 500; text-shadow: 0 1px 2px rgba(0,0,0,0.5); }
.preset-check { position: absolute; top: 4px; right: 6px; color: white; font-size: 14px; }

.btn-link { background: none; border: none; color: var(--accent); font-size: 13px; cursor: pointer; margin-top: 8px; }
.btn-primary {
  padding: 8px 16px; border: none; border-radius: 8px;
  background: var(--accent); color: var(--text-inverse); font-size: 13px; cursor: pointer;
}
.btn-primary:hover { background: var(--accent-hover); }
.upload-label { display: inline-block; cursor: pointer; }
.empty-hint { padding: 24px; color: var(--text-hint); font-size: 13px; text-align: center; }
.toggle-row { display: flex; align-items: center; gap: 12px; font-size: 13px; }
.toggle-switch { position: relative; width: 44px; height: 24px; display: inline-block; }
.toggle-switch input { opacity: 0; width: 0; height: 0; }
.toggle-slider {
  position: absolute; inset: 0; background: var(--border-default); border-radius: 12px; cursor: pointer; transition: 0.2s;
}
.toggle-slider::before {
  content: ''; position: absolute; height: 18px; width: 18px;
  left: 3px; bottom: 3px; background: white; border-radius: 50%; transition: 0.2s;
}
.toggle-switch input:checked + .toggle-slider { background: var(--accent); }
.toggle-switch input:checked + .toggle-slider::before { transform: translateX(20px); }
.slider-row { display: flex; align-items: center; gap: 12px; }
.slider-row input[type="range"] { flex: 1; }
.slider-value { font-size: 13px; color: var(--text-muted); min-width: 40px; }
.btn-save {
  padding: 10px 32px; border: none; border-radius: 10px;
  background: var(--accent); color: var(--text-inverse); font-size: 15px; cursor: pointer;
}
.btn-save:hover { background: var(--accent-hover); }
.saved-hint { margin-left: 12px; font-size: 13px; color: var(--success-text); }
</style>
