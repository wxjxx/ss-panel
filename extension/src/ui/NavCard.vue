<template>
  <div
    class="nav-card"
    :title="item.url"
    @click="openUrl"
    @contextmenu.prevent="showMenu"
  >
    <div class="nav-card-icon">
      <img v-if="item.icon && !iconFailed" :src="item.icon" :alt="item.title" @error="onIconError" />
      <span v-else class="nav-card-placeholder">{{ firstChar }}</span>
    </div>
    <span class="nav-card-title">{{ item.title }}</span>
    <div v-if="menuVisible" class="nav-card-menu">
      <button @click.stop="onEdit">Edit</button>
      <button @click.stop="onDelete">Delete</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue';
import type { NavItem } from '@/core/types';

const props = defineProps<{ item: NavItem }>();
const emit = defineEmits<{ edit: [id: string]; delete: [id: string] }>();

const menuVisible = ref(false);
const iconFailed = ref(false);

const firstChar = computed(() => props.item.title.charAt(0).toUpperCase());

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
.nav-card {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 16px 12px;
  border-radius: 12px;
  cursor: pointer;
  transition: background 0.15s;
  min-width: 96px;
}
.nav-card:hover {
  background: rgba(0, 0, 0, 0.06);
}
.nav-card-icon {
  width: 48px;
  height: 48px;
  border-radius: 12px;
  background: #f0f0f0;
  display: flex;
  align-items: center;
  justify-content: center;
  margin-bottom: 8px;
  overflow: hidden;
}
.nav-card-icon img {
  width: 32px;
  height: 32px;
  object-fit: contain;
}
.nav-card-placeholder {
  font-size: 20px;
  font-weight: 600;
  color: #666;
}
.nav-card-title {
  font-size: 13px;
  color: #333;
  text-align: center;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 96px;
}
.nav-card-menu {
  position: absolute;
  top: 8px;
  right: 8px;
  background: white;
  border-radius: 8px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
  padding: 4px 0;
  z-index: 10;
}
.nav-card-menu button {
  display: block;
  width: 100%;
  padding: 8px 16px;
  border: none;
  background: none;
  cursor: pointer;
  font-size: 13px;
  text-align: left;
}
.nav-card-menu button:hover {
  background: #f5f5f5;
}
</style>
