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
        :tile-size="tileSize"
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
  tileSize?: 'small' | 'large';
}>();

const tileGridStyle = computed(() => {
  if (props.tileSize === 'large') {
    return { gridTemplateColumns: 'repeat(auto-fill, minmax(260px, 1fr))' };
  }
  // Small: fixed-width columns that don't stretch
  return { gridTemplateColumns: 'repeat(auto-fill, 96px)' };
});

defineEmits<{
  add: [];
  edit: [id: string];
  delete: [id: string];
}>();
</script>

<style scoped>
.glass-card {
  background: var(--glass-bg);
  backdrop-filter: blur(24px);
  -webkit-backdrop-filter: blur(24px);
  border: 1px solid var(--glass-border);
  border-radius: var(--radius-xl);
  padding: 1.25rem;
  box-shadow: var(--shadow-sm);
  transition: all 0.3s;
  animation: card-reveal 0.4s ease both;
}

@keyframes card-reveal {
  from {
    opacity: 0;
    transform: translateY(12px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.glass-card:hover {
  box-shadow: var(--shadow-card);
  background: var(--glass-bg-hover);
  transform: translateY(-1px);
}

.card-header {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 1rem;
  padding-bottom: 0.75rem;
  border-bottom: 1px solid var(--glass-border);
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
  color: var(--text-primary);
  line-height: 28px;
}

.add-btn {
  margin-left: auto;
  width: 28px; height: 28px;
  border: none;
  border-radius: 50%;
  background: var(--glass-bg);
  color: var(--text-secondary);
  font-size: 18px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s, transform 0.15s;
  line-height: 1;
}

.add-btn:hover {
  background: var(--glass-bg-hover);
  color: var(--text-primary);
}

.add-btn:active {
  transform: scale(0.9);
}

.tile-grid {
  display: grid;
  gap: 0.5rem;
  justify-content: center;
}
</style>
