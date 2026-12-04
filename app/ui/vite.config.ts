import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// Tauri 在开发时访问 devUrl，生产构建读取 frontendDist（见 app/src-tauri/tauri.conf.json）。
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  envPrefix: ['VITE_', 'TAURI_'],
  build: {
    target: 'esnext',
    outDir: 'dist',
    emptyOutDir: true,
    sourcemap: false,
  },
});
