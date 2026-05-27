<template>
  <aside class="sidebar" :class="{ collapsed }">
    <div class="sidebar-toggle" @click="collapsed = !collapsed">
      {{ collapsed ? '▶' : '◀' }}
    </div>

    <div v-if="!collapsed" class="sidebar-menu">
      <div class="menu-group-label">导航</div>
      <div
        v-for="item in navItems"
        :key="item.key"
        class="menu-item"
        :class="{ active: activeKey === item.key }"
        @click="$emit('select', item.key)"
      >
        <span class="menu-icon">{{ item.icon }}</span>
        <span>{{ item.label }}</span>
      </div>

      <div v-if="isAdmin" class="menu-group-label">系统</div>
      <div
        v-if="isAdmin"
        class="menu-item"
        :class="{ active: activeKey === 'users' }"
        @click="$emit('select', 'users')"
      >
        <span class="menu-icon">👥</span>
        <span>用户管理</span>
      </div>

      <div class="menu-group-label">账户</div>
      <div
        class="menu-item"
        :class="{ active: activeKey === 'account' }"
        @click="$emit('select', 'account')"
      >
        <span class="menu-icon">🔑</span>
        <span>修改密码</span>
      </div>
      <div class="menu-item logout-item" @click="onLogout">
        <span class="menu-icon">🚪</span>
        <span>退出登录</span>
      </div>
    </div>

    <div v-else class="sidebar-icons">
      <span v-for="item in navItems" :key="item.key"
        :title="item.label" class="sidebar-icon"
        :class="{ active: activeKey === item.key }"
        @click="$emit('select', item.key)">{{ item.icon }}</span>
      <span v-if="isAdmin" title="用户管理" class="sidebar-icon"
        :class="{ active: activeKey === 'users' }"
        @click="$emit('select', 'users')">👥</span>
      <span title="修改密码" class="sidebar-icon"
        :class="{ active: activeKey === 'account' }"
        @click="$emit('select', 'account')">🔑</span>
      <span title="退出登录" class="sidebar-icon" @click="onLogout">🚪</span>
    </div>
  </aside>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue';
import { useStore } from '@/core/store';

defineProps<{
  activeKey: string;
}>();

const emit = defineEmits<{
  select: [key: string];
}>();

const store = useStore();
const collapsed = ref(false);
const isAdmin = computed(() => store.isAdmin);

const navItems = [
  { key: 'general', icon: '⚙️', label: '通用设置' },
  { key: 'categories', icon: '📂', label: '分类管理' },
  { key: 'icons', icon: '🖼️', label: '图标库' },
  { key: 'background', icon: '🎨', label: '背景设置' },
  { key: 'search', icon: '🔍', label: '搜索引擎' },
  { key: 'data', icon: '📤', label: '数据管理' },
];

function onLogout() {
  store.logout();
}
</script>

<style scoped>
.sidebar {
  width: 200px;
  background: var(--surface-base);
  border-right: 1px solid var(--border-subtle);
  padding: 16px 0;
  flex-shrink: 0;
  position: relative;
  transition: width 0.2s;
}
.sidebar.collapsed { width: 56px; }
.sidebar-toggle {
  position: absolute;
  top: 8px; right: 8px;
  font-size: 12px; cursor: pointer; color: var(--text-hint); padding: 4px;
}
.menu-group-label {
  padding: 12px 20px 4px;
  font-size: 11px; color: var(--text-hint);
  text-transform: uppercase; letter-spacing: 0.5px;
}
.menu-item {
  padding: 10px 20px; font-size: 14px; color: var(--text-secondary);
  cursor: pointer; display: flex; align-items: center; gap: 8px;
}
.menu-item:hover { background: var(--surface-hover); }
.menu-item.active { color: var(--accent); background: var(--accent-light); font-weight: 500; }
.menu-icon { font-size: 16px; }
.logout-item { color: var(--danger); }
.sidebar-icons {
  display: flex; flex-direction: column; align-items: center;
  gap: 16px; padding-top: 24px;
}
.sidebar-icon { font-size: 18px; cursor: pointer; opacity: 0.5; }
.sidebar-icon.active { opacity: 1; }
</style>
