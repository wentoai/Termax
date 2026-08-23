import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import path from 'path'
import pkg from './package.json' with { type: 'json' }
import { iconPurgePlugin } from './icon-purge.ts'

export default defineConfig({
  plugins: [react(), tailwindcss(), iconPurgePlugin()],
  resolve: {
    alias: { '@': path.resolve(import.meta.dirname, 'src') },
  },
  server: {
    port: 3000,
    // strictPort：端口被占用时直接报错而非静默切换 3001/3002。
    // devUrl 固定 3000，vite 漂移端口会导致 WebView2 origin 变化，
    // localStorage（设置/窗口状态）按 origin 隔离，表现为"重启后设置失效"
    strictPort: true,
  },
  build: {
    rollupOptions: {
      output: {
        entryFileNames: `assets/[name]-${pkg.name}-${pkg.version}-[hash:8].js`,
        chunkFileNames: `assets/[name]-${pkg.name}-${pkg.version}-[hash:8].js`,
        assetFileNames: `assets/[name]-${pkg.name}-${pkg.version}-[hash:8][extname]`,
        manualChunks(id) {
          if (id.includes('node_modules/@xterm')) return 'xterm';
          if (id.includes('node_modules/@dnd-kit')) return 'dndkit';
        },
      },
    },
  },
})
