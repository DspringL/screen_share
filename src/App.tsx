import { useState, useEffect } from "react";
import { AgentPage } from "./pages/AgentPage";
import { ControllerPage } from "./pages/ControllerPage";

// 自动测试模式：通过 Vite define 注入
// - VITE_AUTO_MODE=controller：主控端自动启动服务器
// - VITE_AUTO_MODE=agent：被控端自动连接
const AUTO_MODE = import.meta.env.VITE_AUTO_MODE as string;
const AUTO_AGENT_ADDRESS = import.meta.env.VITE_AUTO_AGENT_ADDRESS as string;

function App() {
  const [mode, setMode] = useState<"controller" | "agent" | null>(null);

  // 自动测试模式：跳过模式选择界面
  useEffect(() => {
    if (AUTO_MODE === "controller") {
      console.log("[AutoTest] 自动模式：主控端");
      setMode("controller");
    } else if (AUTO_MODE === "agent") {
      console.log("[AutoTest] 自动模式：被控端，目标地址:", AUTO_AGENT_ADDRESS);
      setMode("agent");
    }
  }, []);

  if (!mode) {
    return (
      <div className="flex items-center justify-center h-screen bg-gray-900">
        <div className="text-center">
          <h1 className="text-4xl font-bold text-white mb-8">ScreenShare</h1>
          <p className="text-gray-400 mb-8">选择运行模式</p>
          <div className="flex gap-4 justify-center">
            <button
              onClick={() => setMode("controller")}
              className="px-8 py-4 bg-blue-600 hover:bg-blue-700 text-white rounded-lg font-semibold transition-colors"
            >
              主控端
            </button>
            <button
              onClick={() => setMode("agent")}
              className="px-8 py-4 bg-green-600 hover:bg-green-700 text-white rounded-lg font-semibold transition-colors"
            >
              被控端
            </button>
          </div>
        </div>
      </div>
    );
  }

  if (mode === "agent") {
    return (
      <AgentPage
        onBack={() => setMode(null)}
        autoConnect={AUTO_MODE === "agent" ? AUTO_AGENT_ADDRESS : undefined}
      />
    );
  }

  if (mode === "controller") {
    return (
      <ControllerPage
        onBack={() => setMode(null)}
        autoStart={AUTO_MODE === "controller"}
      />
    );
  }

  return null;
}

export default App;
