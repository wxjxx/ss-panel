<template>
  <div class="popup">
    <header class="popup-header">
      <h1>添加书签</h1>
    </header>

    <div v-if="loading" class="loading">加载中...</div>

    <form v-else class="popup-form" @submit.prevent="onSave">
      <div class="form-row">
        <label>标题</label>
        <input v-model="form.title" type="text" placeholder="书签标题" />
      </div>

      <div class="form-row">
        <label>链接</label>
        <input v-model="form.url" type="text" readonly />
      </div>

      <div class="form-row">
        <label>图标</label>
        <div class="icon-row">
          <img v-if="form.icon" :src="form.icon" class="icon-preview" />
          <span v-else class="icon-empty">无</span>
          <input v-model="form.icon" type="text" placeholder="图标 URL" class="icon-input" />
        </div>
      </div>

      <div class="form-row">
        <label>分类</label>
        <select v-model="form.categoryId">
          <option :value="undefined">未分类</option>
          <option v-for="cat in store.categories" :key="cat.id" :value="cat.id">
            {{ cat.name }}
          </option>
        </select>
      </div>

      <div class="form-row">
        <label>说明</label>
        <input v-model="form.description" type="text" placeholder="可选" />
      </div>

      <div class="form-actions">
        <button type="submit" class="btn-save" :disabled="saving">
          {{ saving ? '保存中...' : '保存' }}
        </button>
      </div>

      <p v-if="message" class="message" :class="messageType">{{ message }}</p>
    </form>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onMounted } from 'vue';
import { useStore } from '@/core/store';

const store = useStore();

const loading = ref(true);
const saving = ref(false);
const message = ref('');
const messageType = ref<'ok' | 'err'>('ok');

const form = reactive({
  title: '',
  url: '',
  icon: '',
  description: '',
  categoryId: undefined as string | undefined,
});

onMounted(async () => {
  try {
    await store.loadData();
    const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
    if (tab) {
      form.title = tab.title || '';
      form.url = tab.url || '';
      form.icon = tab.favIconUrl
        || `https://www.google.com/s2/favicons?domain=${new URL(tab.url || '').hostname}&sz=64`;
    }
  } catch {
    message.value = '无法获取当前页面信息';
    messageType.value = 'err';
  }
  loading.value = false;
});

async function onSave() {
  if (!form.title || !form.url) {
    message.value = '标题和链接不能为空';
    messageType.value = 'err';
    return;
  }

  saving.value = true;
  message.value = '';

  try {
    await store.addItem({
      title: form.title,
      url: form.url,
      icon: form.icon || undefined,
      description: form.description || undefined,
      categoryId: form.categoryId,
      sortOrder: store.items.length,
    });
    message.value = '已添加';
    messageType.value = 'ok';
    setTimeout(() => window.close(), 800);
  } catch {
    message.value = '保存失败';
    messageType.value = 'err';
  }
  saving.value = false;
}
</script>

<style>
*, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }

/* ── Design tokens (popup runs standalone, no access to newtab tokens) ── */
:root {
  --accent: #004ae0;
  --accent-hover: #0036b3;
  --accent-light: #e8f0fe;
  --accent-gradient: linear-gradient(135deg, #004ae0, #2f65ff);
  --text-primary: #1a1c1e;
  --text-secondary: #5f6368;
  --text-muted: #80868b;
  --text-hint: #9aa0a6;
  --text-inverse: #ffffff;
  --surface-base: #ffffff;
  --surface-subtle: #f8f9fa;
  --surface-hover: #f1f3f4;
  --surface-active: #e8eaed;
  --surface-overlay: rgba(0, 0, 0, 0.04);
  --border-default: #dadce0;
  --border-subtle: #e8eaed;
  --radius-sm: 6px;
  --radius-md: 8px;
  --radius-lg: 10px;
  --danger: #d93025;
  --success-text: #1e8e3e;
}

@media (prefers-color-scheme: dark) {
  :root {
    --accent: #6aa0ff;
    --accent-hover: #8ab4ff;
    --accent-light: rgba(106, 160, 255, 0.12);
    --accent-gradient: linear-gradient(135deg, #4d8dff, #6aa0ff);
    --text-primary: #e8eaed;
    --text-secondary: #9aa0a6;
    --text-muted: #80868b;
    --text-hint: #5f6368;
    --text-inverse: #ffffff;
    --surface-base: #1e1e1e;
    --surface-subtle: #1a1a1a;
    --surface-hover: #2d2d2d;
    --surface-active: #353535;
    --surface-overlay: rgba(255, 255, 255, 0.04);
    --border-default: #3c4043;
    --border-subtle: #2d2d2d;
    --danger: #f28b82;
    --success-text: #81c995;
  }
}

body {
  width: 300px;
  font-family: 'Hanken Grotesk', sans-serif;
  background: var(--surface-subtle);
  color: var(--text-primary);
}

.popup-header {
  padding: 10px 14px;
  background: var(--accent-gradient);
  color: var(--text-inverse);
}

.popup-header h1 {
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 14px;
  font-weight: 600;
  letter-spacing: -0.01em;
}

.loading {
  padding: 28px 14px;
  text-align: center;
  color: var(--text-muted);
  font-size: 13px;
}

.popup-form {
  padding: 12px 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.form-row {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.form-row label {
  font-size: 11px;
  font-weight: 600;
  color: var(--text-muted);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.form-row input,
.form-row select {
  padding: 6px 10px;
  border: 1px solid var(--border-default);
  border-radius: var(--radius-sm);
  font-family: 'Hanken Grotesk', sans-serif;
  font-size: 13px;
  color: var(--text-primary);
  background: var(--surface-base);
  outline: none;
  transition: border-color 0.15s;
}

.form-row input:focus,
.form-row select:focus {
  border-color: var(--accent);
}

.form-row input[readonly] {
  background: var(--surface-active);
  color: var(--text-secondary);
  font-size: 12px;
}

.icon-row {
  display: flex;
  align-items: center;
  gap: 6px;
}

.icon-preview {
  width: 24px;
  height: 24px;
  border-radius: 4px;
  flex-shrink: 0;
}

.icon-empty {
  width: 24px;
  height: 24px;
  border-radius: 4px;
  background: var(--surface-active);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 10px;
  color: var(--text-hint);
  flex-shrink: 0;
}

.icon-input {
  flex: 1;
}

.form-actions {
  padding-top: 2px;
}

.btn-save {
  width: 100%;
  padding: 7px 0;
  background: var(--accent-gradient);
  color: var(--text-inverse);
  border: none;
  border-radius: var(--radius-sm);
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.2s, transform 0.1s;
}

.btn-save:hover {
  background: var(--accent-hover);
}

.btn-save:active {
  transform: scale(0.98);
}

.btn-save:disabled {
  opacity: 0.5;
  cursor: not-allowed;
  transform: none;
}

.message {
  text-align: center;
  font-size: 12px;
}

.message.ok { color: var(--success-text); }
.message.err { color: var(--danger); }
</style>
