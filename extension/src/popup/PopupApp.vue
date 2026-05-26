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

body {
  width: 380px;
  font-family: 'Hanken Grotesk', sans-serif;
  background: var(--surface-subtle);
  color: var(--text-primary);
}

.popup-header {
  padding: 16px 20px;
  background: var(--accent-gradient);
  color: var(--text-inverse);
}

.popup-header h1 {
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 16px;
  font-weight: 600;
}

.loading {
  padding: 32px 20px;
  text-align: center;
  color: var(--text-muted);
}

.popup-form {
  padding: 16px 20px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.form-row {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.form-row label {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-muted);
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.form-row input,
.form-row select {
  padding: 8px 12px;
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  font-family: 'Hanken Grotesk', sans-serif;
  font-size: 14px;
  color: var(--text-primary);
  background: var(--surface-base);
  outline: none;
  transition: border-color 0.2s;
}

.form-row input:focus,
.form-row select:focus {
  border-color: var(--accent);
}

.form-row input[readonly] {
  background: var(--surface-active);
  color: var(--text-muted);
}

.icon-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.icon-preview {
  width: 28px;
  height: 28px;
  border-radius: 4px;
  flex-shrink: 0;
}

.icon-empty {
  width: 28px;
  height: 28px;
  border-radius: 4px;
  background: var(--border-default);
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
  padding-top: 4px;
}

.btn-save {
  width: 100%;
  padding: 10px 0;
  background: var(--accent-gradient);
  color: var(--text-inverse);
  border: none;
  border-radius: var(--radius-lg);
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-save:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(0, 74, 224, 0.3);
}

.btn-save:disabled {
  opacity: 0.6;
  cursor: not-allowed;
  transform: none;
  box-shadow: none;
}

.message {
  text-align: center;
  font-size: 13px;
}

.message.ok { color: var(--success-text); }
.message.err { color: var(--danger); }
</style>
