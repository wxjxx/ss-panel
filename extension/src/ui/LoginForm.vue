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

      <button class="skip-btn" @click="onSkip" :disabled="loading">跳过登录，使用本地存储</button>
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

function onSkip() {
  store.logout();
  store.loadData();
}
</script>

<style scoped>
.login-overlay {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 100vh;
  background: var(--surface-overlay);
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
}

.login-card {
  position: relative;
  background: var(--glass-bg-stronger);
  backdrop-filter: blur(28px) saturate(140%);
  -webkit-backdrop-filter: blur(28px) saturate(140%);
  border: 1px solid var(--glass-border-strong);
  border-radius: var(--radius-xl);
  padding: 40px 36px;
  width: 400px;
  box-shadow:
    var(--shadow-modal),
    inset 0 1px 0 rgba(255,255,255,0.1);
}

/* Card highlight — top edge light refraction */
.login-card::before {
  content: '';
  position: absolute;
  top: 0; left: 16px; right: 16px;
  height: 1px;
  background: linear-gradient(90deg, transparent, rgba(255,255,255,0.3), transparent);
  border-radius: 1px;
}

.login-logo {
  text-align: center;
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 30px;
  font-weight: 700;
  background: var(--accent-gradient);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
  letter-spacing: -0.01em;
}

.login-subtitle {
  text-align: center;
  font-size: 13px;
  color: var(--text-muted);
  margin-bottom: 28px;
  margin-top: 4px;
}

.login-field {
  margin-bottom: 16px;
}

.login-field label {
  display: block;
  font-size: 12px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: 6px;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.login-field input {
  width: 100%;
  padding: 10px 14px;
  background: var(--glass-bg);
  border: 1px solid var(--glass-border-strong);
  border-radius: var(--radius-lg);
  font-size: 14px;
  color: var(--text-primary);
  box-sizing: border-box;
  outline: none;
  transition: border-color 0.2s, box-shadow 0.2s;
}

.login-field input:focus {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px var(--accent-light);
}

.login-field input::placeholder {
  color: var(--text-hint);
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
  border-radius: var(--radius-md);
  cursor: pointer;
  border: 1px solid var(--glass-border-strong);
  transition: border-color 0.2s;
}

.captcha-img:hover {
  border-color: var(--accent);
}

.login-error {
  font-size: 13px;
  color: var(--danger);
  margin-bottom: 14px;
  text-align: center;
  padding: 8px 12px;
  background: var(--danger-bg);
  border-radius: var(--radius-md);
}

.login-btn {
  width: 100%;
  padding: 12px;
  border: none;
  border-radius: var(--radius-lg);
  background: var(--accent-gradient);
  color: var(--text-inverse);
  font-family: 'Plus Jakarta Sans', sans-serif;
  font-size: 15px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.2s;
  margin-top: 4px;
}

.login-btn:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 16px rgba(0, 74, 224, 0.3);
}

.login-btn:active {
  transform: translateY(0);
}

.login-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
  transform: none;
}

.skip-btn {
  width: 100%;
  padding: 8px;
  border: none;
  background: transparent;
  color: var(--text-muted);
  font-size: 12px;
  cursor: pointer;
  margin-top: 8px;
  transition: color 0.15s;
}

.skip-btn:hover {
  color: var(--text-secondary);
}

.skip-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

@media (prefers-reduced-transparency: reduce) {
  .login-overlay {
    background: var(--surface-subtle);
    backdrop-filter: none;
  }
  .login-card {
    background: var(--surface-base);
    backdrop-filter: none;
  }
  .login-field input {
    background: var(--surface-base);
    border-color: var(--border-default);
  }
}
</style>
