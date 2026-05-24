<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>背景设置</h2>
        <p class="panel-desc">自定义新标签页背景样式</p>
      </div>
    </div>

    <div class="setting-group">
      <label class="setting-label">背景类型</label>
      <div class="type-tabs">
        <button v-for="t in types" :key="t.key" class="type-tab"
          :class="{ active: form.type === t.key }" @click="form.type = t.key">{{ t.label }}</button>
      </div>
    </div>

    <div v-if="form.type === 'preset'" class="setting-group">
      <label class="setting-label">预设背景</label>
      <div class="preset-grid">
        <div v-for="p in PRESET_BACKGROUNDS" :key="p.id"
          class="preset-item"
          :class="{ selected: form.presetId === p.id }"
          :style="{ background: p.css }"
          :title="p.name"
          @click="form.presetId = p.id"
        >
          <span class="preset-name">{{ p.name }}</span>
          <span v-if="form.presetId === p.id" class="preset-check">✓</span>
        </div>
      </div>
    </div>

    <div v-if="form.type === 'custom'" class="setting-group">
      <label class="setting-label">自定义背景图</label>
      <div class="custom-upload">
        <label class="btn-primary upload-label">
          选择图片
          <input type="file" accept="image/*" hidden @change="onCustomUpload" />
        </label>
        <span v-if="form.customDataUrl" class="upload-hint">已上传背景图</span>
      </div>
    </div>

    <div class="setting-group">
      <label class="setting-label">毛玻璃效果</label>
      <div class="toggle-row">
        <span>{{ form.glassEffect ? '已开启' : '已关闭' }}</span>
        <label class="toggle-switch">
          <input type="checkbox" v-model="form.glassEffect" />
          <span class="toggle-slider"></span>
        </label>
      </div>
    </div>

    <div class="setting-group">
      <label class="setting-label">背景透明度</label>
      <div class="slider-row">
        <input type="range" min="20" max="100" v-model.number="opacityPercent" />
        <span class="slider-value">{{ opacityPercent }}%</span>
      </div>
    </div>

    <div class="setting-group">
      <button class="btn-save" @click="save">保存设置</button>
      <span v-if="saved" class="saved-hint">已保存</span>
    </div>
  </section>
</template>

<script setup lang="ts">
import { reactive, ref, onMounted } from 'vue';
import { useStore } from '@/core/store';
import { PRESET_BACKGROUNDS, type BackgroundSettings } from '@/core/types';

const store = useStore();

const types = [
  { key: 'none' as const, label: '无背景' },
  { key: 'preset' as const, label: '预设背景' },
  { key: 'custom' as const, label: '自定义' },
];

const BG_KEY = 'ss-panel-background';

const form = reactive<BackgroundSettings>({
  type: 'none',
  glassEffect: false,
  opacity: 1.0,
});

const opacityPercent = ref(100);
const saved = ref(false);

onMounted(() => {
  const raw = localStorage.getItem(BG_KEY);
  if (raw) {
    try {
      const parsed = JSON.parse(raw);
      Object.assign(form, parsed);
      opacityPercent.value = Math.round((form.opacity || 1.0) * 100);
    } catch { /* ignore */ }
  }
});

function save() {
  form.opacity = opacityPercent.value / 100;
  localStorage.setItem(BG_KEY, JSON.stringify({ ...form }));
  saved.value = true;
  setTimeout(() => { saved.value = false; }, 2000);
}

async function onCustomUpload(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file || file.size > 5 * 1024 * 1024) {
    alert('图片大小不能超过 5MB');
    return;
  }

  // Upload to server if in remote mode
  const backend = store.settings.backendUrl;
  const token = store.auth.token;
  if (backend && token) {
    try {
      const formData = new FormData();
      formData.append('file', file);
      const res = await fetch(`${backend}/api/upload`, {
        method: 'POST',
        headers: { 'Authorization': `Bearer ${token}` },
        body: formData,
      });
      if (res.ok) {
        const data = await res.json();
        form.customDataUrl = data.url;
      } else {
        alert('上传失败');
      }
    } catch {
      alert('上传失败，无法连接到服务器');
    }
  } else {
    // Local fallback: data URL
    const reader = new FileReader();
    reader.onload = () => {
      form.customDataUrl = reader.result as string;
    };
    reader.readAsDataURL(file);
  }
}
</script>

<style scoped>
.content-panel { background: white; border-radius: 10px; padding: 20px; box-shadow: 0 1px 3px rgba(0,0,0,0.05); }
.panel-header { margin-bottom: 20px; }
.panel-header h2 { font-size: 16px; font-weight: 600; margin: 0; }
.panel-desc { font-size: 12px; color: #999; margin: 2px 0 0; }
.setting-group { margin-bottom: 20px; }
.setting-label { display: block; font-size: 14px; font-weight: 500; color: #333; margin-bottom: 8px; }
.type-tabs { display: flex; gap: 8px; }
.type-tab {
  padding: 6px 16px; border: 1px solid #ddd; border-radius: 8px;
  background: white; font-size: 13px; cursor: pointer;
}
.type-tab.active { border-color: #1a73e8; color: #1a73e8; background: #e8f0fe; }
.preset-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(100px, 1fr)); gap: 8px; }
.preset-item {
  height: 64px; border-radius: 10px;
  display: flex; align-items: center; justify-content: center;
  position: relative; cursor: pointer; border: 2px solid transparent;
}
.preset-item.selected { border-color: #1a73e8; }
.preset-name { color: white; font-size: 12px; font-weight: 500; text-shadow: 0 1px 2px rgba(0,0,0,0.5); }
.preset-check { position: absolute; top: 4px; right: 6px; color: white; font-size: 14px; }
.custom-upload { display: flex; align-items: center; gap: 12px; }
.upload-label { display: inline-block; cursor: pointer; }
.upload-hint { font-size: 13px; color: #999; }
.toggle-row { display: flex; align-items: center; gap: 12px; font-size: 13px; }
.toggle-switch { position: relative; width: 44px; height: 24px; display: inline-block; }
.toggle-switch input { opacity: 0; width: 0; height: 0; }
.toggle-slider {
  position: absolute; inset: 0; background: #ccc; border-radius: 12px; cursor: pointer; transition: 0.2s;
}
.toggle-slider::before {
  content: ''; position: absolute; height: 18px; width: 18px;
  left: 3px; bottom: 3px; background: white; border-radius: 50%; transition: 0.2s;
}
.toggle-switch input:checked + .toggle-slider { background: #1a73e8; }
.toggle-switch input:checked + .toggle-slider::before { transform: translateX(20px); }
.slider-row { display: flex; align-items: center; gap: 12px; }
.slider-row input[type="range"] { flex: 1; }
.slider-value { font-size: 13px; color: #666; min-width: 40px; }
.btn-primary {
  padding: 8px 16px; border: none; border-radius: 8px;
  background: #1a73e8; color: white; font-size: 13px; cursor: pointer;
}
.btn-primary:hover { background: #1557b0; }
.btn-save {
  padding: 10px 32px; border: none; border-radius: 10px;
  background: #1a73e8; color: white; font-size: 15px; cursor: pointer;
}
.btn-save:hover { background: #1557b0; }
.saved-hint { margin-left: 12px; font-size: 13px; color: #1e8e3e; }
</style>
