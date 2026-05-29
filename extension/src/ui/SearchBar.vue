<template>
  <div class="search-pill" :class="{ focused }">
    <span class="search-leading">
      <span class="material-symbols-outlined">search</span>
    </span>

    <!-- Input -->
    <input
      ref="inputRef"
      type="text"
      :value="modelValue"
      placeholder="实时过滤书签，按 Enter 使用浏览器默认搜索引擎搜索"
      @input="$emit('update:modelValue', ($event.target as HTMLInputElement).value)"
      @keydown.enter="onEnter"
      @focus="focused = true"
      @blur="focused = false"
    />

    <!-- Trailing -->
    <div class="trailing">
      <span class="shortcut-hint"><kbd>⌘</kbd><kbd>K</kbd></span>
      <button class="search-btn" @click="onEnter" aria-label="搜索">
        <span class="material-symbols-outlined">search</span>
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';

defineProps<{ modelValue: string }>();
defineEmits<{ 'update:modelValue': [value: string] }>();

const inputRef = ref<HTMLInputElement | null>(null);
const focused = ref(false);

function onEnter() {
  const query = (inputRef.value?.value || '').trim();
  if (!query) return;
  if (typeof chrome === 'undefined' || !chrome.search?.query) return;
  chrome.search.query({ text: query, disposition: 'CURRENT_TAB' });
}
</script>

<style scoped>
.search-pill {
  position: relative;
  z-index: 10;
  display: flex;
  align-items: center;
  background: var(--glass-bg-strong);
  backdrop-filter: blur(32px);
  -webkit-backdrop-filter: blur(32px);
  border-radius: var(--radius-full);
  padding: 0.5rem;
  border: 1px solid var(--glass-border-strong);
  box-shadow: var(--shadow-search);
  transition: all 0.3s;
}

.search-pill.focused {
  background: var(--glass-bg-stronger);
  box-shadow: var(--shadow-search-focus);
  border-color: var(--glass-border-strong);
}

.search-leading {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  color: var(--text-secondary);
  flex-shrink: 0;
}

.search-leading .material-symbols-outlined {
  font-size: 20px;
  color: var(--text-muted);
}

/* ── Input ── */
input {
  flex: 1;
  border: none;
  background: transparent;
  outline: none;
  font-family: 'Hanken Grotesk', sans-serif;
  font-size: 16px;
  color: var(--text-primary);
  min-width: 0;
  padding: 0 0.25rem;
}

input::placeholder {
  color: var(--text-muted);
}

/* ── Trailing ── */
.trailing {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding-right: 0.25rem;
  flex-shrink: 0;
}

.shortcut-hint {
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 2px 8px;
  background: var(--surface-hover);
  border-radius: 4px;
  border: 1px solid var(--border-default);
  font-family: 'Hanken Grotesk', sans-serif;
  font-size: 12px;
  color: var(--text-muted);
}

.shortcut-hint kbd {
  font-family: inherit;
  font-size: 12px;
}

@media (max-width: 640px) {
  .shortcut-hint { display: none; }
}

.search-btn {
  width: 40px;
  height: 40px;
  border-radius: 50%;
  border: none;
  background: var(--accent);
  color: var(--text-inverse);
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  box-shadow: var(--shadow-md);
  transition: transform 0.2s;
}

.search-btn:hover {
  transform: scale(1.05);
}

.search-btn:active {
  transform: scale(0.95);
}

.search-btn .material-symbols-outlined {
  font-size: 20px;
}

</style>
