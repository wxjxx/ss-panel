<template>
  <div class="search-pill" :class="{ focused }">
    <!-- Engine Selector -->
    <button class="engine-btn" @click.stop="showEngines = !showEngines" title="选择搜索引擎">
      <img
        v-if="engineFavicon(currentEngine.key)"
        class="engine-icon"
        :src="engineFavicon(currentEngine.key)!"
        alt=""
      />
      <span v-else class="engine-icon-placeholder">
        <span class="material-symbols-outlined">search</span>
      </span>
      <span class="engine-name">{{ currentEngine.name }}</span>
      <span class="material-symbols-outlined engine-arrow">expand_more</span>
    </button>

    <div class="divider"></div>

    <!-- Input -->
    <input
      ref="inputRef"
      type="text"
      :value="modelValue"
      :placeholder="`实时过滤书签，按 Enter 使用 ${currentEngine.name} 搜索`"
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

    <!-- Engine Dropdown -->
    <div v-if="showEngines" class="engine-dropdown">
      <div
        v-for="eng in engines"
        :key="eng.key"
        class="engine-option"
        :class="{ active: eng.key === selectedKey }"
        @click.stop="selectEngine(eng.key)"
      >
        <img
          v-if="engineFavicon(eng.key)"
          class="engine-option-icon"
          :src="engineFavicon(eng.key)!"
          alt=""
        />
        <span v-else class="engine-option-icon-placeholder">
          <span class="material-symbols-outlined">search</span>
        </span>
        <span class="engine-option-name">{{ eng.name }}</span>
        <span v-if="eng.key === selectedKey" class="material-symbols-outlined check">check</span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';

defineProps<{ modelValue: string }>();
const emit = defineEmits<{ 'update:modelValue': [value: string] }>();

const inputRef = ref<HTMLInputElement | null>(null);
const showEngines = ref(false);
const focused = ref(false);

interface SearchEngine {
  key: string;
  name: string;
  url: string;
}

const CUSTOM_ENGINES_KEY = 'ss-panel-custom-engines';

function loadEngines(): SearchEngine[] {
  const builtin: SearchEngine[] = [
    { key: 'google', name: 'Google', url: 'https://www.google.com/search?q=' },
    { key: 'bing', name: 'Bing', url: 'https://www.bing.com/search?q=' },
    { key: 'duckduckgo', name: 'DuckDuckGo', url: 'https://duckduckgo.com/?q=' },
    { key: 'baidu', name: '百度', url: 'https://www.baidu.com/s?wd=' },
    { key: 'github', name: 'GitHub', url: 'https://github.com/search?q=' },
  ];
  try {
    const custom: SearchEngine[] = JSON.parse(localStorage.getItem(CUSTOM_ENGINES_KEY) || '[]');
    return [...builtin, ...custom];
  } catch { return builtin; }
}

const engines = ref(loadEngines());
const ENGINE_KEY = 'ss-panel-search-engine';
const selectedKey = ref(localStorage.getItem(ENGINE_KEY) || 'google');
const currentEngine = computed(() => engines.value.find((e) => e.key === selectedKey.value) || engines.value[0]);

const ENGINE_FAVICONS: Record<string, string> = {
  google: 'https://www.google.com/favicon.ico',
  bing: 'https://www.bing.com/favicon.ico',
  duckduckgo: 'https://duckduckgo.com/favicon.ico',
  baidu: 'https://www.baidu.com/favicon.ico',
  github: 'https://github.com/favicon.ico',
};

function engineFavicon(key: string): string | undefined {
  return ENGINE_FAVICONS[key];
}

function selectEngine(key: string) {
  selectedKey.value = key;
  localStorage.setItem(ENGINE_KEY, key);
  showEngines.value = false;
}

function onEnter() {
  const query = (inputRef.value?.value || '').trim();
  if (!query) return;
  const url = currentEngine.value.url + encodeURIComponent(query);
  window.location.href = url;
}

function closeDropdown(e: MouseEvent) {
  if (showEngines.value) showEngines.value = false;
}

onMounted(() => document.addEventListener('click', closeDropdown));
onUnmounted(() => document.removeEventListener('click', closeDropdown));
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

/* ── Engine Button ── */
.engine-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0.25rem 0.75rem 0.25rem 0.75rem;
  border-radius: 9999px;
  border: none;
  background: transparent;
  cursor: pointer;
  color: var(--text-secondary);
  font-family: 'Hanken Grotesk', sans-serif;
  font-size: 14px;
  flex-shrink: 0;
  transition: background 0.2s, transform 0.15s;
}

.engine-btn:hover {
  background: var(--glass-bg-hover);
}

.engine-btn:active {
  transform: scale(0.96);
}

.engine-icon {
  width: 20px;
  height: 20px;
  border-radius: 2px;
}

.engine-icon-placeholder {
  width: 20px;
  height: 20px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.engine-icon-placeholder .material-symbols-outlined {
  font-size: 18px;
  color: var(--text-muted);
}

.engine-name {
  font-weight: 500;
}

.engine-arrow {
  font-size: 16px !important;
  color: var(--text-hint);
}

/* ── Divider ── */
.divider {
  width: 1px;
  height: 24px;
  background: var(--border-default);
  margin: 0 0.5rem;
  flex-shrink: 0;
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

/* ── Engine Dropdown ── */
.engine-dropdown {
  position: absolute;
  top: calc(100% + 8px);
  left: 8px;
  background: var(--surface-base);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-search);
  min-width: 180px;
  z-index: 60;
  padding: 6px 0;
  border: 1px solid var(--border-subtle);
}

.engine-option {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 16px;
  font-size: 14px;
  font-family: 'Hanken Grotesk', sans-serif;
  color: var(--text-primary);
  cursor: pointer;
  transition: background 0.1s;
  gap: 8px;
}

.engine-option-icon {
  width: 16px;
  height: 16px;
  flex-shrink: 0;
  border-radius: 2px;
}

.engine-option-icon-placeholder {
  width: 16px;
  height: 16px;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: center;
}

.engine-option-icon-placeholder .material-symbols-outlined {
  font-size: 14px;
  color: var(--text-hint);
}

.engine-option-name {
  flex: 1;
}

.engine-option:hover {
  background: var(--surface-hover);
}

.engine-option.active {
  color: var(--accent);
  font-weight: 500;
}

.engine-option .check {
  font-size: 18px;
  color: var(--accent);
}
</style>
