import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// https://vitejs.dev/config/
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  // 主控端：不注入 VITE_AUTO_MODE（正常模式）
  define: {
    'import.meta.env.VITE_AUTO_MODE': JSON.stringify('controller'),
    'import.meta.env.VITE_AUTO_AGENT_ADDRESS': JSON.stringify(''),
  },
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: ['./src/__tests__/setup.ts'],
  },
});
