<template>
  <div
    class="site-tile"
    @click="openUrl"
    @contextmenu.prevent="showMenu"
  >
    <div class="tile-icon">
      <img v-if="item.icon && !iconFailed" :src="iconSrc" :alt="item.title" @error="onIconError" />
      <span v-else class="tile-placeholder">{{ firstChar }}</span>
    </div>
    <span class="tile-label">{{ item.title }}</span>

    <!-- Description Tooltip -->
    <div v-if="item.description" class="tile-tooltip">{{ item.description }}</div>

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

const props = defineProps<{ item: NavItem }>();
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
  window.location.href = props.item.url;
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
  gap: 8px;
  padding: 8px;
  border-radius: 12px;
  cursor: pointer;
  transition: background 0.15s;
}

.site-tile:hover {
  background: rgba(255, 255, 255, 0.5);
}

.site-tile:hover .tile-tooltip {
  opacity: 1;
  visibility: visible;
}

/* ── Description Tooltip ── */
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
  background: rgba(0, 0, 0, 0.06);
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  transition: transform 0.2s;
}

.site-tile:hover .tile-icon {
  transform: scale(1.1);
}

.tile-icon img {
  width: 24px;
  height: 24px;
  object-fit: contain;
}

.tile-placeholder {
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 18px;
  font-weight: 700;
  color: #737687;
}

.tile-label {
  font-family: 'Hanken Grotesk', sans-serif;
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.05em;
  color: #434655;
  text-align: center;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  width: 100%;
  line-height: 16px;
}

/* ── Context Menu ── */
.context-menu {
  position: absolute;
  top: 4px;
  right: 4px;
  background: white;
  border-radius: 8px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.15);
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
  color: #333;
  white-space: nowrap;
}

.context-menu button:hover {
  background: #f5f5f5;
}
</style>
