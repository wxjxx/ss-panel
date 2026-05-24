<template>
  <div class="login-overlay">
    <div class="login-card">
      <div class="login-logo">SS Panel</div>
      <div class="login-subtitle">个人导航面板</div>

      <div class="login-field">
        <label>服务器地址</label>
        <input v-model="serverUrl" placeholder="http://localhost:3000" @keyup.enter="onLogin" />
      </div>
      <div class="login-field">
        <label>用户名</label>
        <input v-model="username" placeholder="请输入用户名" @keyup.enter="onLogin" />
      </div>
      <div class="login-field">
        <label>密码</label>
        <input v-model="password" type="password" placeholder="请输入密码" @keyup.enter="onLogin" />
      </div>

      <div v-if="needCaptcha" class="login-field">
        <label>验证码</label>
        <div class="captcha-row">
          <input v-model="captchaCode" placeholder="请输入验证码" @keyup.enter="onLogin" />
          <img v-if="captchaImage" :src="captchaImage" class="captcha-img" @click="refreshCaptcha" title="点击刷新" />
        </div>
      </div>

      <div v-if="errorMsg" class="login-error">{{ errorMsg }}</div>

      <button class="login-btn" @click="onLogin" :disabled="loading">
        {{ loading ? '登录中...' : '登 录' }}
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useStore } from '@/core/store';

const store = useStore();

const serverUrl = ref(store.settings.backendUrl || '');
const username = ref('');
const password = ref('');
const captchaCode = ref('');
const captchaImage = ref('');
const captchaId = ref('');
const needCaptcha = ref(false);
const errorMsg = ref('');
const loading = ref(false);

async function refreshCaptcha() {
  try {
    const data = await store.fetchCaptcha();
    captchaId.value = data.captcha_id;
    captchaImage.value = data.image;
  } catch { /* server may be down */ }
}

async function onLogin() {
  if (!serverUrl.value.trim()) {
    errorMsg.value = '请输入服务器地址';
    return;
  }
  if (!username.value || !password.value) {
    errorMsg.value = '请输入用户名和密码';
    return;
  }

  // Save backend URL before login
  const url = serverUrl.value.trim().replace(/\/$/, '');
  store.settings.backendUrl = url;
  localStorage.setItem('ss-panel-settings', JSON.stringify(store.settings));

  loading.value = true;
  errorMsg.value = '';
  try {
    await store.login(
      username.value,
      password.value,
      needCaptcha.value ? captchaId.value : undefined,
      needCaptcha.value ? captchaCode.value : undefined,
    );
    await store.loadData();
  } catch (e: any) {
    const msg = e.message || '登录失败';
    errorMsg.value = msg;
    if (msg.includes('验证码')) {
      needCaptcha.value = true;
      await refreshCaptcha();
    }
    loading.value = false;
  }
}
</script>

<style scoped>
.login-overlay {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 100vh;
  background: #f0f2f5;
}
.login-card {
  background: white;
  border-radius: 16px;
  padding: 36px 32px;
  width: 380px;
  box-shadow: 0 4px 24px rgba(0, 0, 0, 0.08);
}
.login-logo {
  text-align: center;
  font-size: 28px;
  font-weight: 700;
  color: #1a73e8;
}
.login-subtitle {
  text-align: center;
  font-size: 13px;
  color: #999;
  margin-bottom: 24px;
}
.login-field {
  margin-bottom: 14px;
}
.login-field label {
  display: block;
  font-size: 13px;
  color: #666;
  margin-bottom: 4px;
}
.login-field input {
  width: 100%;
  padding: 10px 12px;
  border: 1px solid #ddd;
  border-radius: 10px;
  font-size: 14px;
  box-sizing: border-box;
  outline: none;
}
.login-field input:focus {
  border-color: #1a73e8;
}
.captcha-row {
  display: flex;
  gap: 10px;
  align-items: center;
}
.captcha-row input {
  flex: 1;
}
.captcha-img {
  width: 100px;
  height: 40px;
  border-radius: 8px;
  cursor: pointer;
  border: 1px solid #ddd;
}
.login-error {
  font-size: 13px;
  color: #e74c3c;
  margin-bottom: 12px;
  text-align: center;
}
.login-btn {
  width: 100%;
  padding: 12px;
  border: none;
  border-radius: 10px;
  background: #1a73e8;
  color: white;
  font-size: 15px;
  cursor: pointer;
}
.login-btn:hover { background: #1557b0; }
.login-btn:disabled { opacity: 0.6; cursor: not-allowed; }
</style>
