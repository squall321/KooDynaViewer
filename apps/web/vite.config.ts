import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import wasm from 'vite-plugin-wasm';
import topLevelAwait from 'vite-plugin-top-level-await';
import path from 'path';
import fs from 'fs';

// Custom plugin to receive logs from browser
function logReceiverPlugin() {
  return {
    name: 'log-receiver',
    configureServer(server: any) {
      server.middlewares.use('/api/logs', (req: any, res: any) => {
        if (req.method === 'POST') {
          let body = '';
          req.on('data', (chunk: any) => { body += chunk; });
          req.on('end', () => {
            const logPath = path.resolve(__dirname, 'debug-logs.txt');
            fs.writeFileSync(logPath, body);
            console.log(`[LogReceiver] Saved ${body.length} bytes to debug-logs.txt`);
            res.writeHead(200, { 'Content-Type': 'text/plain' });
            res.end('OK');
          });
        } else {
          res.writeHead(405);
          res.end('Method not allowed');
        }
      });
    },
  };
}

export default defineConfig({
  plugins: [
    react(),
    wasm(),
    topLevelAwait(),
    logReceiverPlugin(),
  ],
  resolve: {
    alias: {
      '@koodyna/wasm': path.resolve(__dirname, '../../packages/viewer/src/wasm/pkg'),
    },
  },
  server: {
    port: 3050,
    strictPort: true,
    open: false,
    fs: {
      // Allow serving files from the wasm pkg directory
      allow: ['..', '../../packages/viewer/src/wasm/pkg'],
    },
    // Disable HMR for WebGPU stability - use full page reload instead
    hmr: false,
  },
  build: {
    outDir: 'dist',
    sourcemap: true,
    target: 'esnext',
  },
  optimizeDeps: {
    exclude: ['@koodyna/wasm'],
  },
});
