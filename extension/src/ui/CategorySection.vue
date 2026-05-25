<template>
  <section class="glass-card">
    <div class="card-header">
      <span class="card-icon" :style="{ color: color }">
        <span class="material-symbols-outlined" style="font-variation-settings: 'FILL' 1;">{{ icon }}</span>
      </span>
      <h3 class="card-title">{{ name }}</h3>
      <button class="add-btn" title="添加书签" @click="$emit('add')">+</button>
    </div>
    <div class="tile-grid" :style="tileGridStyle">
      <NavCard
        v-for="item in items"
        :key="item.id"
        :item="item"
        @edit="(id: string) => $emit('edit', id)"
        @delete="(id: string) => $emit('delete', id)"
      />
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import type { NavItem } from '@/core/types';
import NavCard from './NavCard.vue';

const props = defineProps<{
  name: string;
  items: NavItem[];
  icon: string;
  color: string;
  tileColumns?: number | 'auto';
}>();

const tileGridStyle = computed(() => {
  const cols = props.tileColumns;
  if (!cols || cols === 'auto') {
    return { gridTemplateColumns: 'repeat(auto-fill, minmax(80px, 1fr))' };
  }
  return { gridTemplateColumns: `repeat(${cols}, 1fr)` };
});

defineEmits<{
  add: [];
  edit: [id: string];
  delete: [id: string];
}>();
</script>

<style scoped>
.glass-card {
  background: rgba(255, 255, 255, 0.25);
  backdrop-filter: blur(24px);
  -webkit-backdrop-filter: blur(24px);
  border: 1px solid rgba(255, 255, 255, 0.2);
  border-radius: 16px;
  padding: 1.25rem;
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.04);
  transition: all 0.3s;
}

.glass-card:hover {
  box-shadow: 0 16px 40px rgba(0, 0, 0, 0.08);
  background: rgba(255, 255, 255, 0.34);
}

.card-header {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 1rem;
  padding-bottom: 0.75rem;
  border-bottom: 1px solid rgba(255, 255, 255, 0.2);
}

.card-icon {
  display: flex;
  align-items: center;
  justify-content: center;
}

.card-icon .material-symbols-outlined {
  font-size: 22px;
}

.card-title {
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 20px;
  font-weight: 600;
  color: #1a1c1e;
  line-height: 28px;
}

.add-btn {
  margin-left: auto;
  width: 28px; height: 28px;
  border: none;
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.35);
  color: #434655;
  font-size: 18px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s;
  line-height: 1;
}

.add-btn:hover {
  background: rgba(255, 255, 255, 0.55);
  color: #1a1c1e;
}

.tile-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(80px, 1fr));
  gap: 0.5rem;
}

@media (max-width: 480px) {
  .tile-grid {
    grid-template-columns: repeat(auto-fill, minmax(72px, 1fr));
  }
}
</style>
