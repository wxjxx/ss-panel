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
        <input v-model="form.url" placeholder="https://..." />
      </div>
      <div class="dialog-field">
        <label>图标</label>
        <div class="icon-row">
          <div class="icon-preview">
            <img v-if="form.icon && !iconFailed" :src="iconPreviewSrc" @error="onIconError" />
            <span v-else class="icon-placeholder">?</span>
          </div>
          <button type="button" class="btn-fetch" @click="fetchFavicon" :disabled="fetchingIcon">
            {{ fetchingIcon ? '获取中...' : '自动获取' }}
          </button>
        </div>
        <input v-model="form.icon" placeholder="或手动输入图标 URL" style="margin-top:8px;" />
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
import type { NavItem, Category } from '@/core/types';
import { useStore } from '@/core/store';

const store = useStore();

const props = defineProps<{
  visible: boolean;
  item?: NavItem | null;
  categoryId?: string;
  categories: Category[];
}>();

const emit = defineEmits<{
  save: [data: { title: string; url: string; icon?: string; categoryId?: string }];
  close: [];
}>();

const form = reactive({
  title: '',
  url: '',
  icon: '',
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
    form.categoryId = props.item?.categoryId ?? props.categoryId;
  }
});

const fetchingIcon = ref(false);
const iconFailed = ref(false);

function onIconError() {
  iconFailed.value = true;
}

async function fetchFavicon() {
  if (!form.url) return;
  fetchingIcon.value = true;
  iconFailed.value = false;
  try {
    const domain = new URL(form.url).hostname;
    const backend = store.settings.backendUrl;
    const token = store.auth.token;

    let dataUrl = '';
    if (backend && token) {
      // Use backend proxy to avoid CORS
      const res = await fetch(`${backend}/api/favicon?domain=${encodeURIComponent(domain)}`, {
        headers: { 'Authorization': `Bearer ${token}` },
      });
      if (res.ok) {
        const data = await res.json();
        if (data.icon) dataUrl = data.icon;
      }
    } else {
      // Fallback: direct fetch (may fail due to CORS)
      const res = await fetch(`https://www.google.com/s2/favicons?domain=${domain}&sz=64`);
      if (res.ok) {
        const blob = await res.blob();
        dataUrl = await new Promise<string>((resolve) => {
          const reader = new FileReader();
          reader.onload = () => resolve(reader.result as string);
          reader.readAsDataURL(blob);
        });
      }
    }

    if (dataUrl) form.icon = dataUrl;
  } catch {
    // silently fail — user can set icon manually
  } finally {
    fetchingIcon.value = false;
  }
}

function onSave() {
  emit('save', {
    title: form.title,
    url: form.url,
    icon: form.icon || undefined,
    categoryId: form.categoryId,
  });
}
</script>

<style scoped>
.dialog-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.4);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
}
.dialog {
  background: white;
  border-radius: 16px;
  padding: 24px;
  width: 400px;
  max-width: 90vw;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.2);
}
h3 { margin: 0 0 16px; font-size: 18px; }
.dialog-field { margin-bottom: 12px; }
.dialog-field label {
  display: block;
  font-size: 13px;
  color: #666;
  margin-bottom: 4px;
}
.dialog-field input,
.dialog-field select {
  width: 100%;
  padding: 8px 12px;
  border: 1px solid #ddd;
  border-radius: 8px;
  font-size: 14px;
  box-sizing: border-box;
}
.dialog-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 16px;
}
.btn-cancel {
  padding: 8px 16px;
  border: 1px solid #ddd;
  border-radius: 8px;
  background: white;
  cursor: pointer;
  font-size: 14px;
}
.btn-save {
  padding: 8px 16px;
  border: none;
  border-radius: 8px;
  background: #1a73e8;
  color: white;
  cursor: pointer;
  font-size: 14px;
}
.btn-save:hover { background: #1557b0; }
.icon-row {
  display: flex;
  align-items: center;
  gap: 10px;
}
.icon-preview {
  width: 48px; height: 48px;
  border-radius: 10px;
  background: #f0f0f0;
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
  color: #ccc;
}
.btn-fetch {
  padding: 8px 14px;
  border: 1px solid #1a73e8;
  border-radius: 8px;
  background: white;
  color: #1a73e8;
  font-size: 13px;
  cursor: pointer;
}
.btn-fetch:hover { background: #e8f0fe; }
.btn-fetch:disabled { opacity: 0.5; cursor: not-allowed; }
</style>
