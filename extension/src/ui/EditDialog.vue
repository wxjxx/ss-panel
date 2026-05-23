<template>
  <div v-if="visible" class="dialog-overlay" @click.self="$emit('close')">
    <div class="dialog">
      <h3>{{ isNew ? 'Add Bookmark' : 'Edit Bookmark' }}</h3>
      <div class="dialog-field">
        <label>Title</label>
        <input v-model="form.title" placeholder="Website name" />
      </div>
      <div class="dialog-field">
        <label>URL</label>
        <input v-model="form.url" placeholder="https://..." />
      </div>
      <div class="dialog-field">
        <label>Icon URL (optional)</label>
        <input v-model="form.icon" placeholder="https://..." />
      </div>
      <div v-if="categories.length" class="dialog-field">
        <label>Category</label>
        <select v-model="form.categoryId">
          <option :value="undefined">None</option>
          <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.name }}</option>
        </select>
      </div>
      <div class="dialog-actions">
        <button class="btn-cancel" @click="$emit('close')">Cancel</button>
        <button class="btn-save" @click="onSave">Save</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { reactive, watch, computed } from 'vue';
import type { NavItem, Category } from '@/core/types';

const props = defineProps<{
  visible: boolean;
  item?: NavItem | null;
  categoryId?: string;
  categories: Category[];
}>();

const emit = defineEmits<{
  save: [data: { title: string; url: string; icon?: string; categoryId?: string }];
  close: [];
}>();

const form = reactive({
  title: '',
  url: '',
  icon: '',
  categoryId: undefined as string | undefined,
});

const isNew = computed(() => !props.item);

watch(() => props.visible, (v) => {
  if (v) {
    form.title = props.item?.title ?? '';
    form.url = props.item?.url ?? '';
    form.icon = props.item?.icon ?? '';
    form.categoryId = props.item?.categoryId ?? props.categoryId;
  }
});

function onSave() {
  emit('save', {
    title: form.title,
    url: form.url,
    icon: form.icon || undefined,
    categoryId: form.categoryId,
  });
}
</script>

<style scoped>
.dialog-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.4);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
}
.dialog {
  background: white;
  border-radius: 16px;
  padding: 24px;
  width: 400px;
  max-width: 90vw;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.2);
}
h3 { margin: 0 0 16px; font-size: 18px; }
.dialog-field { margin-bottom: 12px; }
.dialog-field label {
  display: block;
  font-size: 13px;
  color: #666;
  margin-bottom: 4px;
}
.dialog-field input,
.dialog-field select {
  width: 100%;
  padding: 8px 12px;
  border: 1px solid #ddd;
  border-radius: 8px;
  font-size: 14px;
  box-sizing: border-box;
}
.dialog-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 16px;
}
.btn-cancel {
  padding: 8px 16px;
  border: 1px solid #ddd;
  border-radius: 8px;
  background: white;
  cursor: pointer;
  font-size: 14px;
}
.btn-save {
  padding: 8px 16px;
  border: none;
  border-radius: 8px;
  background: #1a73e8;
  color: white;
  cursor: pointer;
  font-size: 14px;
}
.btn-save:hover { background: #1557b0; }
</style>
