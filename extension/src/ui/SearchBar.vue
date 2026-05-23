<template>
  <div class="search-bar">
    <span class="search-icon">🔍</span>
    <input
      type="text"
      :value="modelValue"
      placeholder="Search bookmarks..."
      @input="$emit('update:modelValue', ($event.target as HTMLInputElement).value)"
    />
  </div>
</template>

<script setup lang="ts">
defineProps<{ modelValue: string }>();
defineEmits<{ 'update:modelValue': [value: string] }>();
</script>

<style scoped>
.search-bar {
  display: flex;
  align-items: center;
  background: #f5f5f5;
  border-radius: 12px;
  padding: 10px 16px;
  gap: 10px;
}
.search-bar input {
  flex: 1;
  border: none;
  background: transparent;
  font-size: 15px;
  outline: none;
  color: #333;
}
.search-bar input::placeholder {
  color: #999;
}
.search-icon { font-size: 16px; }
</style>
