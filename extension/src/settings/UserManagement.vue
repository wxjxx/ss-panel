<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>用户管理</h2>
        <p class="panel-desc">管理系统用户与角色权限</p>
      </div>
      <button class="btn-primary" @click="openCreate">+ 新建用户</button>
    </div>

    <div class="table-wrap">
      <div class="table-header">
        <span>用户名</span><span>角色</span><span>状态</span><span>创建时间</span><span>操作</span>
      </div>
      <div v-for="u in users" :key="u.id" class="table-row">
        <span class="username">{{ u.username }}</span>
        <span><span class="tag" :class="u.role">{{ u.role }}</span></span>
        <span><span class="tag" :class="u.disabled ? 'disabled' : 'active'">{{ u.disabled ? '已禁用' : '正常' }}</span></span>
        <span class="date">{{ u.createdAt.slice(0, 10) }}</span>
        <div class="row-actions">
          <button class="btn-link" @click="openEdit(u)">编辑</button>
          <button v-if="u.username !== store.auth.username" class="btn-link danger" @click="onDelete(u.id)">删除</button>
        </div>
      </div>
      <div v-if="loading" class="empty-hint">加载中...</div>
      <div v-else-if="fetchError" class="error-hint">{{ fetchError }}</div>
      <div v-else-if="users.length === 0" class="empty-hint">暂无用户</div>
    </div>

    <!-- Edit/Create Dialog -->
    <div v-if="showDialog" class="dialog-overlay" @click.self="showDialog = false">
      <div class="dialog">
        <h3>{{ editingUser ? '编辑用户' : '新建用户' }}</h3>
        <div class="dialog-field">
          <label>用户名</label>
          <input v-model="form.username" placeholder="请输入用户名" />
        </div>
        <div class="dialog-field">
          <label>{{ editingUser ? '新密码（留空不修改）' : '密码' }}</label>
          <input v-model="form.password" type="password" :placeholder="editingUser ? '留空则不修改密码' : '至少6位'" />
        </div>
        <div class="dialog-field">
          <label>角色</label>
          <select v-model="form.role">
            <option value="user">user</option>
            <option value="admin">admin</option>
          </select>
        </div>
        <div v-if="editingUser" class="dialog-field">
          <label>状态</label>
          <label class="checkbox-label">
            <input type="checkbox" v-model="form.disabled" /> 禁用账号
          </label>
        </div>
        <div v-if="errorMsg" class="login-error">{{ errorMsg }}</div>
        <div class="dialog-actions">
          <button class="btn-secondary" @click="showDialog = false">取消</button>
          <button class="btn-primary" @click="onSave">{{ editingUser ? '保存更改' : '创建用户' }}</button>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue';
import { useStore } from '@/core/store';
import type { UserInfo } from '@/core/types';

const store = useStore();
const users = ref<UserInfo[]>([]);
const loading = ref(true);
const fetchError = ref('');
const showDialog = ref(false);
const editingUser = ref<UserInfo | null>(null);
const errorMsg = ref('');

const form = reactive({
  username: '',
  password: '',
  role: 'user',
  disabled: false,
});

function headers(): Record<string, string> {
  return {
    'Content-Type': 'application/json',
    'Authorization': `Bearer ${store.auth.token}`,
  };
}

async function fetchUsers() {
  loading.value = true;
  fetchError.value = '';
  try {
    const url = `${store.settings.backendUrl}/api/admin/users`;
    const res = await fetch(url, { headers: headers() });
    if (res.ok) {
      users.value = await res.json();
    } else if (res.status === 401 || res.status === 403) {
      fetchError.value = '无管理员权限，请确认当前账户为 admin 角色';
    } else {
      const err = await res.json().catch(() => ({}));
      fetchError.value = err.error || `请求失败 (${res.status})`;
    }
  } catch {
    fetchError.value = `无法连接到服务器 (${store.settings.backendUrl || '未配置后端地址'})`;
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  editingUser.value = null;
  form.username = '';
  form.password = '';
  form.role = 'user';
  form.disabled = false;
  errorMsg.value = '';
  showDialog.value = true;
}

function openEdit(u: UserInfo) {
  editingUser.value = u;
  form.username = u.username;
  form.password = '';
  form.role = u.role;
  form.disabled = u.disabled;
  errorMsg.value = '';
  showDialog.value = true;
}

async function onSave() {
  if (!form.username.trim()) return;
  errorMsg.value = '';
  const body: Record<string, any> = { username: form.username.trim() };
  if (form.password) body.password = form.password;
  body.role = form.role;
  if (editingUser.value) body.disabled = form.disabled;

  const url = editingUser.value
    ? `${store.settings.backendUrl}/api/admin/users/${editingUser.value.id}`
    : `${store.settings.backendUrl}/api/admin/users`;
  const method = editingUser.value ? 'PUT' : 'POST';

  try {
    const res = await fetch(url, { method, headers: headers(), body: JSON.stringify(body) });
    if (!res.ok) {
      const err = await res.json().catch(() => ({}));
      errorMsg.value = err.error || '操作失败';
      return;
    }
    showDialog.value = false;
    await fetchUsers();
  } catch {
    errorMsg.value = '网络错误';
  }
}

async function onDelete(id: string) {
  if (!confirm('确定删除此用户？')) return;
  await fetch(`${store.settings.backendUrl}/api/admin/users/${id}`, {
    method: 'DELETE',
    headers: headers(),
  });
  await fetchUsers();
}

onMounted(fetchUsers);
</script>

<style scoped>
.content-panel { background: white; border-radius: 10px; padding: 20px; box-shadow: 0 1px 3px rgba(0,0,0,0.05); }
.panel-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px; }
.panel-header h2 { font-size: 16px; font-weight: 600; margin: 0; }
.panel-desc { font-size: 12px; color: #999; margin: 2px 0 0; }
.btn-primary { padding: 8px 16px; border: none; border-radius: 8px; background: #1a73e8; color: white; font-size: 13px; cursor: pointer; }
.btn-primary:hover { background: #1557b0; }
.btn-secondary { padding: 8px 16px; border: 1px solid #ddd; border-radius: 8px; background: white; font-size: 13px; cursor: pointer; }
.btn-link { background: none; border: none; color: #1a73e8; font-size: 13px; cursor: pointer; }
.btn-link.danger { color: #e74c3c; }
.table-wrap { border: 1px solid #e8eaed; border-radius: 8px; overflow: hidden; }
.table-header { display: grid; grid-template-columns: 2fr 1fr 1fr 1fr 1fr; padding: 10px 16px; background: #f8f9fa; font-size: 12px; font-weight: 600; color: #5f6368; }
.table-row { display: grid; grid-template-columns: 2fr 1fr 1fr 1fr 1fr; padding: 12px 16px; font-size: 13px; align-items: center; border-top: 1px solid #eee; }
.username { font-weight: 500; }
.date { color: #999; font-size: 12px; }
.row-actions { display: flex; gap: 8px; }
.tag { padding: 2px 10px; border-radius: 10px; font-size: 11px; }
.tag.admin { background: #e8f0fe; color: #1a73e8; }
.tag.user { background: #f0f0f0; color: #666; }
.tag.active { background: #e6f4ea; color: #1e8e3e; }
.tag.disabled { background: #fce8e6; color: #c5221f; }
.empty-hint { text-align: center; color: #999; padding: 32px 0; font-size: 14px; }
.error-hint { text-align: center; color: #e74c3c; padding: 32px 16px; font-size: 14px; }
.dialog-overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.4); display: flex; align-items: center; justify-content: center; z-index: 100; }
.dialog { background: white; border-radius: 14px; padding: 24px; width: 420px; box-shadow: 0 8px 32px rgba(0,0,0,0.2); }
.dialog h3 { margin: 0 0 16px; font-size: 18px; }
.dialog-field { margin-bottom: 12px; }
.dialog-field label { display: block; font-size: 13px; color: #666; margin-bottom: 4px; }
.dialog-field input, .dialog-field select { width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 8px; font-size: 14px; box-sizing: border-box; }
.dialog-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 16px; }
.checkbox-label { display: flex; align-items: center; gap: 6px; font-size: 14px; cursor: pointer; }
.checkbox-label input { width: auto; }
.login-error { font-size: 13px; color: #e74c3c; margin-bottom: 12px; text-align: center; }
</style>
