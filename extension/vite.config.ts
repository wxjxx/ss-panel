import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';
import { resolve } from 'path';

export default defineConfig({
  plugins: [vue()],
  resolve: {
    alias: {
      '@': resolve(__dirname, 'src'),
    },
  },
  build: {
    rollupOptions: {
      input: {
        newtab: resolve(__dirname, 'index.html'),
        settings: resolve(__dirname, 'settings.html'),
        'service-worker': resolve(__dirname, 'src/service-worker/index.ts'),
      },
    },
    outDir: 'dist',
  },
});
