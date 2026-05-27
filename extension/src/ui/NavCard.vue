<template>
  <div
    class="site-tile"
    :class="{ 'tile-large': tileSize === 'large' }"
    @click="openUrl"
    @contextmenu.prevent="showMenu"
  >
    <div class="tile-icon" :class="{ 'tile-icon-large': tileSize === 'large' }">
      <img v-if="item.icon && !iconFailed" :src="iconSrc" :alt="item.title" @error="onIconError" />
      <span v-else class="tile-placeholder">{{ firstChar }}</span>
    </div>
    <div v-if="tileSize === 'large'" class="tile-body">
      <span class="tile-label">{{ item.title }}</span>
      <span v-if="item.description" class="tile-desc">{{ item.description }}</span>
    </div>
    <span v-else class="tile-label">{{ item.title }}</span>

    <!-- Description Tooltip (small only) -->
    <div v-if="tileSize !== 'large' && item.description" class="tile-tooltip">{{ item.description }}</div>

    <!-- Context Menu -->
    <div v-if="menuVisible" class="context-menu">
      <button @click.stop="onEdit">编辑</button>
      <button @click.stop="onDelete">删除</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue';
import type { NavItem } from '@/core/types';
import { useStore } from '@/core/store';

const props = defineProps<{ item: NavItem; tileSize?: 'small' | 'large' }>();
const emit = defineEmits<{ edit: [id: string]; delete: [id: string] }>();

const store = useStore();
const menuVisible = ref(false);
const iconFailed = ref(false);

const firstChar = computed(() => props.item.title.charAt(0).toUpperCase());

const iconSrc = computed(() => {
  const icon = props.item.icon;
  if (!icon) return '';
  if (icon.startsWith('data:') || icon.startsWith('http')) return icon;
  const base = store.settings.backendUrl || '';
  return base ? `${base}${icon}` : icon;
});

function openUrl() {
  if (store.settings.openInNewTab) {
    window.open(props.item.url, '_blank');
  } else {
    window.location.href = props.item.url;
  }
}

function showMenu() {
  menuVisible.value = true;
  document.addEventListener('click', hideMenu, { once: true });
}

function onEdit() {
  menuVisible.value = false;
  emit('edit', props.item.id);
}

function onDelete() {
  menuVisible.value = false;
  emit('delete', props.item.id);
}

function onIconError() {
  iconFailed.value = true;
}

function hideMenu() {
  menuVisible.value = false;
}
</script>

<style scoped>
.site-tile {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 10px 6px;
  border-radius: 12px;
  cursor: pointer;
  transition: background 0.15s, transform 0.2s ease, box-shadow 0.2s ease;
  width: 96px;
}

.site-tile:hover {
  background: var(--glass-bg-hover);
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.06);
}

.site-tile:active {
  transform: translateY(0) scale(0.96);
}

.site-tile:hover .tile-tooltip {
  opacity: 1;
  visibility: visible;
}

/* ── Large Tile ── */
.site-tile.tile-large {
  flex-direction: row;
  align-items: flex-start;
  width: 100%;
  padding: 12px;
  gap: 12px;
  border: 1px solid var(--border-subtle);
  background: var(--surface-subtle);
  transition: background 0.15s, transform 0.2s ease, box-shadow 0.2s ease, border-color 0.15s;
}

.site-tile.tile-large:hover {
  background: var(--surface-base);
  border-color: var(--border-default);
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.06);
}

.site-tile.tile-large:active {
  transform: translateY(0) scale(0.98);
}

/* ── Description Tooltip (small only) ── */
.tile-tooltip {
  position: absolute;
  bottom: calc(100% + 6px);
  left: 50%;
  transform: translateX(-50%);
  background: rgba(0, 0, 0, 0.82);
  color: white;
  font-size: 12px;
  font-family: 'Hanken Grotesk', sans-serif;
  padding: 6px 10px;
  border-radius: 6px;
  white-space: nowrap;
  max-width: 200px;
  overflow: hidden;
  text-overflow: ellipsis;
  opacity: 0;
  visibility: hidden;
  transition: opacity 0.15s;
  z-index: 30;
  pointer-events: none;
}

.tile-icon {
  width: 40px;
  height: 40px;
  border-radius: 8px;
  background: var(--surface-hover);
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  transition: transform 0.2s;
  flex-shrink: 0;
}

.tile-icon-large {
  width: 48px;
  height: 48px;
}

.tile-icon img {
  width: 24px;
  height: 24px;
  object-fit: contain;
}

.tile-icon-large img {
  width: 32px;
  height: 32px;
}

.tile-placeholder {
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 18px;
  font-weight: 700;
  color: var(--text-muted);
}

.tile-label {
  font-family: 'Hanken Grotesk', sans-serif;
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.05em;
  color: var(--text-secondary);
  text-align: center;
  overflow: hidden;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  width: 100%;
  line-height: 16px;
  word-break: break-word;
}

.tile-large .tile-label {
  text-align: left;
  font-size: 14px;
}

/* ── Tile Body (large only) ── */
.tile-body {
  display: flex;
  flex-direction: column;
  justify-content: center;
  min-height: 48px;
  flex: 1;
  min-width: 0;
  gap: 4px;
}

.tile-desc {
  font-size: 12px;
  color: var(--text-muted);
  line-height: 16px;
  overflow: hidden;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  word-break: break-word;
}

/* ── Context Menu ── */
.context-menu {
  position: absolute;
  top: 4px;
  right: 4px;
  background: var(--surface-base);
  border-radius: var(--radius-md);
  box-shadow: var(--shadow-dialog);
  padding: 4px 0;
  z-index: 20;
}

.context-menu button {
  display: block;
  width: 100%;
  padding: 6px 14px;
  border: none;
  background: none;
  cursor: pointer;
  font-size: 13px;
  font-family: 'Hanken Grotesk', sans-serif;
  text-align: left;
  color: var(--text-primary);
  white-space: nowrap;
}

.context-menu button:hover {
  background: var(--surface-hover);
}
</style>
