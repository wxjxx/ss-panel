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
  background: rgba(255, 255, 255, 0.6);
  backdrop-filter: blur(32px);
  -webkit-backdrop-filter: blur(32px);
  border-radius: 9999px;
  padding: 0.5rem;
  border: 1px solid rgba(255, 255, 255, 0.5);
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.08);
  transition: all 0.3s;
}

.search-pill.focused {
  background: rgba(255, 255, 255, 0.8);
  box-shadow: 0 12px 48px rgba(0, 0, 0, 0.12);
  border-color: rgba(255, 255, 255, 0.6);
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
  color: #434655;
  font-family: 'Hanken Grotesk', sans-serif;
  font-size: 14px;
  flex-shrink: 0;
  transition: background 0.2s;
}

.engine-btn:hover {
  background: rgba(255, 255, 255, 0.5);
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
  color: #737687;
}

.engine-name {
  font-weight: 500;
}

.engine-arrow {
  font-size: 16px !important;
  color: #999;
}

/* ── Divider ── */
.divider {
  width: 1px;
  height: 24px;
  background: rgba(195, 197, 216, 0.3);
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
  color: #1a1c1e;
  min-width: 0;
  padding: 0 0.25rem;
}

input::placeholder {
  color: #737687;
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
  background: rgba(226, 226, 229, 0.5);
  border-radius: 4px;
  border: 1px solid rgba(195, 197, 216, 0.3);
  font-family: 'Hanken Grotesk', sans-serif;
  font-size: 12px;
  color: #737687;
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
  background: #004ae0;
  color: white;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.1);
  transition: transform 0.2s;
}

.search-btn:hover {
  transform: scale(1.05);
}

.search-btn .material-symbols-outlined {
  font-size: 20px;
}

/* ── Engine Dropdown ── */
.engine-dropdown {
  position: absolute;
  top: calc(100% + 8px);
  left: 8px;
  background: white;
  border-radius: 12px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.14);
  min-width: 180px;
  z-index: 60;
  padding: 6px 0;
  border: 1px solid rgba(0, 0, 0, 0.06);
}

.engine-option {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 16px;
  font-size: 14px;
  font-family: 'Hanken Grotesk', sans-serif;
  color: #333;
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
  color: #999;
}

.engine-option-name {
  flex: 1;
}

.engine-option:hover {
  background: #f5f5f5;
}

.engine-option.active {
  color: #004ae0;
  font-weight: 500;
}

.engine-option .check {
  font-size: 18px;
  color: #004ae0;
}
</style>
