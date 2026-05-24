<template>
  <div class="search-bar">
    <span class="search-icon">🔍</span>
    <input
      ref="inputRef"
      type="text"
      :value="modelValue"
      :placeholder="placeholder"
      @input="$emit('update:modelValue', ($event.target as HTMLInputElement).value)"
      @keydown.enter="onEnter"
    />
    <div class="engine-selector" @click="showEngines = !showEngines" title="选择搜索引擎">
      <span class="engine-label">{{ currentEngine.name }}</span>
      <span class="engine-arrow">▾</span>
      <div v-if="showEngines" class="engine-dropdown">
        <div
          v-for="eng in engines"
          :key="eng.key"
          class="engine-option"
          :class="{ active: eng.key === selectedKey }"
          @click.stop="selectEngine(eng.key)"
        >{{ eng.name }}</div>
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

const placeholder = computed(() => `搜索书签，按回车用 ${currentEngine.value.name} 搜索网页...`);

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
  if (showEngines.value) {
    showEngines.value = false;
  }
}

onMounted(() => document.addEventListener('click', closeDropdown));
onUnmounted(() => document.removeEventListener('click', closeDropdown));
</script>

<style scoped>
.search-bar {
  display: flex;
  align-items: center;
  background: #f5f5f5;
  border-radius: 12px;
  padding: 10px 16px;
  gap: 10px;
  flex: 1;
}
.search-bar input {
  flex: 1;
  border: none;
  background: transparent;
  font-size: 15px;
  outline: none;
  color: #333;
  min-width: 0;
}
.search-bar input::placeholder {
  color: #999;
}
.search-icon { font-size: 16px; flex-shrink: 0; }
.engine-selector {
  position: relative;
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 4px 10px;
  border-radius: 8px;
  cursor: pointer;
  background: #e8e8e8;
  flex-shrink: 0;
  user-select: none;
}
.engine-selector:hover { background: #ddd; }
.engine-label { font-size: 12px; color: #555; }
.engine-arrow { font-size: 10px; color: #999; }
.engine-dropdown {
  position: absolute;
  top: 100%;
  right: 0;
  margin-top: 6px;
  background: white;
  border-radius: 10px;
  box-shadow: 0 4px 20px rgba(0,0,0,0.12);
  min-width: 140px;
  z-index: 50;
  padding: 4px 0;
}
.engine-option {
  padding: 8px 16px;
  font-size: 13px;
  color: #333;
  cursor: pointer;
}
.engine-option:hover { background: #f5f5f5; }
.engine-option.active { color: #1a73e8; font-weight: 500; }
</style>
