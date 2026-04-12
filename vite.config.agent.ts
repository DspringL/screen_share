import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// 被控端专用 Vite 配置（端口 5174，自动测试模式）
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 5174,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  // 被控端自动测试：启动后自动选择被控端模式并连接
  define: {
    'import.meta.env.VITE_AUTO_MODE': JSON.stringify('agent'),
    'import.meta.env.VITE_AUTO_AGENT_ADDRESS': JSON.stringify('127.0.0.1:8888'),
  },
});
