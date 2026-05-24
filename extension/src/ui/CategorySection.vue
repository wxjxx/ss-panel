<template>
  <section class="category-section">
    <div class="category-header">
      <h2 class="category-name">{{ name }}</h2>
      <button class="add-btn" @click="$emit('add')">+ 添加</button>
    </div>
    <div class="category-grid">
      <NavCard
        v-for="item in items"
        :key="item.id"
        :item="item"
        @edit="(id) => $emit('edit', id)"
        @delete="(id) => $emit('delete', id)"
      />
    </div>
  </section>
</template>

<script setup lang="ts">
import type { NavItem } from '@/core/types';
import NavCard from './NavCard.vue';

defineProps<{
  name: string;
  items: NavItem[];
}>();

defineEmits<{
  add: [];
  edit: [id: string];
  delete: [id: string];
}>();
</script>

<style scoped>
.category-section {
  margin-bottom: 24px;
  background: var(--glass-bg, transparent);
  backdrop-filter: blur(var(--glass-blur, 0px));
  -webkit-backdrop-filter: blur(var(--glass-blur, 0px));
  border-radius: 12px;
  padding: 12px;
}
.category-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 8px;
  padding: 0 4px;
}
.category-name {
  font-size: 16px;
  font-weight: 600;
  color: #555;
}
.add-btn {
  background: none;
  border: none;
  color: #1a73e8;
  cursor: pointer;
  font-size: 13px;
  padding: 4px 8px;
  border-radius: 6px;
}
.add-btn:hover {
  background: rgba(26, 115, 232, 0.08);
}
.category-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
  gap: 4px;
}
</style>
