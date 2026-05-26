<template>
  <div v-if="visible" class="dialog-overlay" @click.self="$emit('close')">
    <div class="dialog">
      <h3>{{ isNew ? '添加书签' : '编辑书签' }}</h3>

      <div class="dialog-field">
        <label>标题</label>
        <input v-model="form.title" placeholder="网站名称" />
      </div>

      <div class="dialog-field">
        <label>网址</label>
        <div class="url-row">
          <input v-model="form.url" placeholder="https://..." />
          <button type="button" class="btn-fetch" @click="fetchPageMeta" :disabled="fetching">
            {{ fetching ? '获取中...' : '获取信息' }}
          </button>
        </div>
      </div>

      <div class="dialog-field">
        <label>说明</label>
        <textarea v-model="form.description" placeholder="可选，鼠标悬停书签时显示" rows="2" />
      </div>

      <div class="dialog-field">
        <label>图标</label>
        <div class="icon-preview-row">
          <div class="icon-preview">
            <img v-if="form.icon && !iconFailed" :src="iconPreviewSrc" @error="onIconError" />
            <span v-else class="icon-placeholder">?</span>
          </div>
          <span class="icon-preview-hint">{{ form.icon ? '已设置' : '未设置' }}</span>
        </div>

        <div class="icon-tabs">
          <button type="button" :class="{ active: iconTab === 'fetch' }" @click="iconTab = 'fetch'">在线获取</button>
          <button type="button" :class="{ active: iconTab === 'upload' }" @click="iconTab = 'upload'">本地上传</button>
          <button type="button" :class="{ active: iconTab === 'library' }" @click="iconTab = 'library'">图标库</button>
        </div>

        <!-- Tab: Online Fetch -->
        <div v-if="iconTab === 'fetch'" class="icon-tab-content">
          <p class="tab-hint">点击上方「获取信息」按钮同时获取标题和图标</p>
          <input v-model="form.icon" placeholder="或手动输入图标 URL" />
        </div>

        <!-- Tab: Local Upload -->
        <div v-if="iconTab === 'upload'" class="icon-tab-content">
          <label class="upload-btn">
            <span class="material-symbols-outlined">upload_file</span> 选择图片
            <input type="file" accept="image/*" hidden @change="onUploadIcon" />
          </label>
          <span v-if="uploading" class="upload-status">上传中...</span>
          <span v-else-if="uploadDone" class="upload-status ok">上传成功</span>
        </div>

        <!-- Tab: Icon Library -->
        <div v-if="iconTab === 'library'" class="icon-tab-content">
          <p v-if="iconLibrary.length === 0" class="tab-hint">图标库为空，请先在设置中上传图标</p>
          <div v-else class="icon-grid">
            <div
              v-for="ico in iconLibrary"
              :key="ico.id"
              class="icon-grid-item"
              :class="{ selected: form.icon === libIconUrl(ico) }"
              @click="form.icon = libIconUrl(ico); selectLibIcon()"
            >
              <img :src="libIconUrl(ico)" :alt="ico.domain || ''" @error="(e) => (e.target as HTMLImageElement).style.display='none'" />
            </div>
          </div>
        </div>
      </div>

      <div v-if="categories.length" class="dialog-field">
        <label>分类</label>
        <select v-model="form.categoryId">
          <option :value="undefined">无</option>
          <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.name }}</option>
        </select>
      </div>

      <div class="dialog-actions">
        <button class="btn-cancel" @click="$emit('close')">取消</button>
        <button class="btn-save" @click="onSave">保存</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, watch, computed } from 'vue';
import type { NavItem, Category, IconEntry } from '@/core/types';
import { useStore } from '@/core/store';

const store = useStore();

const props = defineProps<{
  visible: boolean;
  item?: NavItem | null;
  categoryId?: string;
  categories: Category[];
}>();

const emit = defineEmits<{
  save: [data: { title: string; url: string; icon?: string; description?: string; categoryId?: string }];
  close: [];
}>();

const form = reactive({
  title: '',
  url: '',
  icon: '',
  description: '',
  categoryId: undefined as string | undefined,
});

const isNew = computed(() => !props.item);

const iconPreviewSrc = computed(() => {
  const icon = form.icon;
  if (!icon) return '';
  if (icon.startsWith('data:') || icon.startsWith('http')) return icon;
  const base = store.settings.backendUrl || '';
  return base ? `${base}${icon}` : icon;
});

watch(() => props.visible, (v) => {
  if (v) {
    form.title = props.item?.title ?? '';
    form.url = props.item?.url ?? '';
    form.icon = props.item?.icon ?? '';
    form.description = props.item?.description ?? '';
    form.categoryId = props.item?.categoryId ?? props.categoryId;
    iconTab.value = 'fetch';
    uploadDone.value = false;
    iconLibrary.value = [];
  }
});

const fetching = ref(false);
const iconFailed = ref(false);

function onIconError() {
  iconFailed.value = true;
}

// ── Page Meta (title + icon) ──
async function fetchPageMeta() {
  if (!form.url) return;
  fetching.value = true;
  iconFailed.value = false;
  try {
    const backend = store.settings.backendUrl;
    const token = store.auth.token;

    if (backend && token) {
      const res = await fetch(`${backend}/api/page-meta?url=${encodeURIComponent(form.url)}`, {
        headers: { 'Authorization': `Bearer ${token}` },
      });
      if (res.ok) {
        const data = await res.json();
        if (data.title && !form.title) form.title = data.title;
        if (data.icon) form.icon = data.icon;
      }
    } else {
      // Local mode: try HTML icon links first, then Google favicons
      const domain = new URL(form.url).hostname;
      let iconFound = false;

      // Attempt 1: extract icon from page HTML <link> tags
      try {
        const pageRes = await fetch(form.url);
        if (pageRes.ok) {
          const html = await pageRes.text();
          const parser = new DOMParser();
          const doc = parser.parseFromString(html, 'text/html');
          const iconLinks = doc.querySelectorAll(
            'link[rel="icon"], link[rel="shortcut icon"], link[rel="apple-touch-icon"]'
          );
          for (const link of iconLinks) {
            const href = link.getAttribute('href');
            if (!href) continue;
            try {
              const iconUrl = new URL(href, form.url).href;
              const iconRes = await fetch(iconUrl);
              if (iconRes.ok) {
                const blob = await iconRes.blob();
                if (blob.size > 0) {
                  form.icon = await new Promise<string>((resolve) => {
                    const reader = new FileReader();
                    reader.onload = () => resolve(reader.result as string);
                    reader.readAsDataURL(blob);
                  });
                  iconFound = true;
                  break;
                }
              }
            } catch { /* try next icon link */ }
          }
        }
      } catch { /* CORS or network error, fall through to Google */ }

      // Attempt 2: Google favicons service
      if (!iconFound) {
        const res = await fetch(`https://www.google.com/s2/favicons?domain=${domain}&sz=64`);
        if (res.ok) {
          const blob = await res.blob();
          const dataUrl = await new Promise<string>((resolve) => {
            const reader = new FileReader();
            reader.onload = () => resolve(reader.result as string);
            reader.readAsDataURL(blob);
          });
          if (dataUrl) form.icon = dataUrl;
        }
      }
      if (!form.title) form.title = domain.replace('www.', '');
    }
  } catch { /* silently fail */ }
  finally { fetching.value = false; }
}

// ── Icon Tabs ──
const iconTab = ref('fetch');
const uploading = ref(false);
const uploadDone = ref(false);
interface LibIcon {
  id: string;
  domain?: string;
  filePath?: string;
  dataUrl?: string;
}

const iconLibrary = ref<LibIcon[]>([]);

function libIconUrl(ico: LibIcon): string {
  const path = ico.filePath || ico.dataUrl || '';
  if (path.startsWith('data:') || path.startsWith('http')) return path;
  const base = store.settings.backendUrl || '';
  return base ? `${base}${path}` : path;
}

async function loadIconLibrary() {
  const backend = store.settings.backendUrl;
  const token = store.auth.token;
  if (!backend || !token) return;
  try {
    const res = await fetch(`${backend}/api/icons`, {
      headers: { 'Authorization': `Bearer ${token}` },
    });
    if (res.ok) {
      iconLibrary.value = await res.json();
    }
  } catch { /* ignore */ }
}

// Load when tab switches to library
watch(iconTab, (tab) => {
  if (tab === 'library' && iconLibrary.value.length === 0) {
    loadIconLibrary();
  }
});

function selectLibIcon() {
  uploadDone.value = true;
}

async function onUploadIcon(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  uploading.value = true;
  uploadDone.value = false;
  try {
    const backend = store.settings.backendUrl;
    const token = store.auth.token;
    if (backend && token) {
      const fd = new FormData();
      fd.append('file', file);
      const res = await fetch(`${backend}/api/upload`, {
        method: 'POST',
        headers: { 'Authorization': `Bearer ${token}` },
        body: fd,
      });
      if (res.ok) {
        const data = await res.json();
        form.icon = data.url || data.path || '';
        uploadDone.value = true;
      }
    } else {
      // Local mode: read as data URL
      form.icon = await new Promise<string>((resolve) => {
        const reader = new FileReader();
        reader.onload = () => resolve(reader.result as string);
        reader.readAsDataURL(file);
      });
      uploadDone.value = true;
    }
  } catch { /* ignore */ }
  finally { uploading.value = false; }
}

// ── Save ──
function onSave() {
  emit('save', {
    title: form.title,
    url: form.url,
    icon: form.icon || undefined,
    description: form.description || undefined,
    categoryId: form.categoryId,
  });
}
</script>

<style scoped>
.dialog-overlay {
  position: fixed;
  inset: 0;
  background: var(--surface-overlay);
  backdrop-filter: blur(6px);
  -webkit-backdrop-filter: blur(6px);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
}

.dialog {
  position: relative;
  background: var(--glass-bg-stronger);
  backdrop-filter: blur(28px) saturate(140%);
  -webkit-backdrop-filter: blur(28px) saturate(140%);
  border: 1px solid var(--glass-border-strong);
  border-radius: var(--radius-xl);
  padding: 28px 28px 24px;
  width: 480px;
  max-width: 90vw;
  max-height: 90vh;
  overflow-y: auto;
  box-shadow:
    var(--shadow-modal),
    inset 0 1px 0 rgba(255,255,255,0.08);
}

.dialog::before {
  content: '';
  position: absolute;
  top: 0; left: 20px; right: 20px;
  height: 1px;
  background: linear-gradient(90deg, transparent, rgba(255,255,255,0.25), transparent);
  border-radius: 1px;
}

h3 { margin: 0 0 20px; font-size: 18px; font-weight: 600; color: var(--text-primary); }

.dialog-field { margin-bottom: 14px; }

.dialog-field label {
  display: block;
  font-size: 12px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: 6px;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.dialog-field input,
.dialog-field textarea,
.dialog-field select {
  width: 100%;
  padding: 9px 12px;
  background: var(--glass-bg);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-lg);
  font-size: 14px;
  color: var(--text-primary);
  box-sizing: border-box;
  font-family: inherit;
  outline: none;
  transition: border-color 0.2s, box-shadow 0.2s;
}

.dialog-field input:focus,
.dialog-field textarea:focus,
.dialog-field select:focus {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px var(--accent-light);
}

.dialog-field input::placeholder,
.dialog-field textarea::placeholder {
  color: var(--text-hint);
}

.dialog-field textarea { resize: vertical; }

.dialog-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 20px;
}

.btn-cancel {
  padding: 9px 20px;
  border: 1px solid var(--glass-border-strong);
  border-radius: var(--radius-lg);
  background: var(--glass-bg);
  color: var(--text-secondary);
  cursor: pointer;
  font-size: 14px;
  transition: all 0.2s, transform 0.15s;
}

.btn-cancel:hover {
  background: var(--glass-bg-hover);
  color: var(--text-primary);
}

.btn-cancel:active {
  transform: scale(0.97);
}

.btn-save {
  padding: 9px 24px;
  border: none;
  border-radius: var(--radius-lg);
  background: var(--accent-gradient);
  color: var(--text-inverse);
  cursor: pointer;
  font-size: 14px;
  font-weight: 600;
  transition: all 0.2s;
}

.btn-save:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 16px rgba(0, 74, 224, 0.3);
}

.btn-save:active { transform: translateY(0); }

/* ── URL Row ── */
.url-row { display: flex; gap: 8px; }
.url-row input { flex: 1; }

.btn-fetch {
  padding: 9px 16px;
  border: 1px solid var(--accent);
  border-radius: var(--radius-lg);
  background: transparent;
  color: var(--accent);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  flex-shrink: 0;
  transition: all 0.2s, transform 0.15s;
}

.btn-fetch:hover {
  background: var(--accent-light);
}

.btn-fetch:active {
  transform: scale(0.96);
}

.btn-fetch:disabled { opacity: 0.5; cursor: not-allowed; }

/* ── Icon ── */
.icon-preview-row {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 10px;
}

.icon-preview {
  width: 48px; height: 48px;
  border-radius: var(--radius-lg);
  background: var(--glass-bg);
  border: 1px solid var(--border-default);
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  flex-shrink: 0;
}

.icon-preview img {
  width: 32px; height: 32px;
  object-fit: contain;
}

.icon-placeholder {
  font-size: 20px;
  font-weight: 600;
  color: var(--text-hint);
}

.icon-preview-hint {
  font-size: 12px;
  color: var(--text-hint);
}

/* ── Icon Tabs ── */
.icon-tabs {
  display: flex;
  gap: 0;
  margin-bottom: 8px;
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  overflow: hidden;
}

.icon-tabs button {
  flex: 1;
  padding: 7px 0;
  border: none;
  background: var(--glass-bg);
  font-size: 12px;
  cursor: pointer;
  color: var(--text-muted);
  transition: all 0.15s;
}

.icon-tabs button.active {
  background: var(--accent);
  color: var(--text-inverse);
}

.icon-tab-content {
  padding: 10px;
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  background: var(--glass-bg);
}

.tab-hint {
  font-size: 12px;
  color: var(--text-hint);
  margin: 0 0 8px;
}

/* ── Upload ── */
.upload-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 8px 14px;
  border: 1px dashed var(--accent);
  border-radius: var(--radius-md);
  color: var(--accent);
  font-size: 13px;
  cursor: pointer;
  transition: background 0.2s;
}

.upload-btn:hover { background: var(--accent-light); }
.upload-btn .material-symbols-outlined { font-size: 18px; }
.upload-status { font-size: 12px; margin-left: 8px; color: var(--text-hint); }
.upload-status.ok { color: var(--success); }

/* ── Icon Grid ── */
.icon-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(44px, 1fr));
  gap: 6px;
  max-height: 160px;
  overflow-y: auto;
}

.icon-grid-item {
  width: 44px; height: 44px;
  border-radius: var(--radius-md);
  background: var(--glass-bg);
  border: 1px solid var(--border-default);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  overflow: hidden;
  transition: border-color 0.15s, background 0.15s;
}

.icon-grid-item:hover {
  background: var(--glass-bg-hover);
}

.icon-grid-item.selected {
  border-color: var(--accent);
  background: var(--accent-light);
}

.icon-grid-item img {
  width: 24px; height: 24px;
  object-fit: contain;
}

@media (prefers-reduced-transparency: reduce) {
  .dialog-overlay { backdrop-filter: none; }
  .dialog {
    background: var(--surface-base);
    backdrop-filter: none;
    border-color: var(--border-subtle);
  }
  .dialog-field input,
  .dialog-field textarea,
  .dialog-field select {
    background: var(--surface-base);
    border-color: var(--border-default);
  }
  .icon-tabs button { background: var(--surface-hover); }
  .icon-tab-content { background: var(--surface-subtle); border-color: var(--border-subtle); }
  .icon-grid-item { background: var(--surface-active); }
  .icon-preview { background: var(--surface-active); }
}
</style>
