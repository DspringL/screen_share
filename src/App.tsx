import { useState } from "react";

function App() {
  const [mode, setMode] = useState<"controller" | "agent" | null>(null);

  if (!mode) {
    return (
      <div className="flex items-center justify-center h-screen bg-gray-900">
        <div className="text-center">
          <h1 className="text-4xl font-bold text-white mb-8">ScreenShare</h1>
          <p className="text-gray-400 mb-8">选择运行模式</p>
          <div className="flex gap-4">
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

  return (
    <div className="h-screen bg-gray-900 text-white p-8">
      <div className="flex justify-between items-center mb-8">
        <h1 className="text-2xl font-bold">
          {mode === "controller" ? "主控端" : "被控端"}
        </h1>
        <button
          onClick={() => setMode(null)}
          className="px-4 py-2 bg-gray-700 hover:bg-gray-600 rounded transition-colors"
        >
          返回
        </button>
      </div>
      <div className="text-center text-gray-400 mt-20">
        <p>{mode === "controller" ? "主控端界面开发中..." : "被控端界面开发中..."}</p>
      </div>
    </div>
  );
}

export default App;
