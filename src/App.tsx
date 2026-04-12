import { useState, useEffect } from "react";
import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
import { AgentPage } from "./pages/AgentPage";
import { ControllerPage } from "./pages/ControllerPage";

const AUTO_MODE = import.meta.env.VITE_AUTO_MODE as string;
const AUTO_AGENT_ADDRESS = import.meta.env.VITE_AUTO_AGENT_ADDRESS as string;

const WINDOW_SIZES = {
  home:       { width: 400,  height: 400,  minWidth: 400, minHeight: 400, maxWidth: 400,  maxHeight: 400,  resizable: false },
  controller: { width: 1280, height: 800,  minWidth: 900, minHeight: 600, maxWidth: 9999, maxHeight: 9999, resizable: true  },
  agent:      { width: 760,  height: 600,  minWidth: 600, minHeight: 480, maxWidth: 9999, maxHeight: 9999, resizable: true  },
};

async function resizeWindow(mode: keyof typeof WINDOW_SIZES) {
  try {
    const win = getCurrentWindow();
    const s = WINDOW_SIZES[mode];

    // 1. 先解除 resizable 限制，否则 setSize 在锁定状态下无效
    await win.setResizable(true);

    if (s.resizable) {
      // 功能页：清除 maxSize 限制（传 null），再设 minSize 和 size
      await win.setMaxSize(null);
      await win.setMinSize(new LogicalSize(s.minWidth, s.minHeight));
      await win.setSize(new LogicalSize(s.width, s.height));
    } else {
      // 首页：先设 size，再用 min/max 锁死
      await win.setSize(new LogicalSize(s.width, s.height));
      await win.setMinSize(new LogicalSize(s.minWidth, s.minHeight));
      await win.setMaxSize(new LogicalSize(s.maxWidth, s.maxHeight));
      await win.setResizable(false);
    }

    await win.center();
  } catch (e) {
    console.warn('窗口调整失败:', e);
  }
}

function App() {
  const [mode, setMode] = useState<"controller" | "agent" | null>(null);

  useEffect(() => {
    if (AUTO_MODE === "controller") { resizeWindow("controller"); setMode("controller"); }
    else if (AUTO_MODE === "agent") { resizeWindow("agent"); setMode("agent"); }
  }, []);

  if (!mode) {
    return (
      <div className="flex items-center justify-center h-screen"
        style={{ background: 'radial-gradient(ellipse at 50% 0%, #1a0a10 0%, #0f0f13 60%)' }}>

        {/* 背景装饰光晕 */}
        <div className="absolute top-0 left-1/2 -translate-x-1/2 w-[600px] h-[300px] rounded-full opacity-20 blur-3xl pointer-events-none"
          style={{ background: 'radial-gradient(circle, #e05a7a 0%, transparent 70%)' }} />

        <div className="text-center animate-fade-in-up relative z-10">
          {/* Logo 区域 */}
          <div className="mb-3 flex justify-center">
            <div className="w-20 h-20 rounded-2xl flex items-center justify-center shadow-2xl"
              style={{ background: 'linear-gradient(135deg, #e05a7a 0%, #8b1a2a 100%)', boxShadow: '0 8px 32px rgba(224,90,122,0.4)' }}>
              <svg className="w-10 h-10 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5}
                  d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />
              </svg>
            </div>
          </div>

          {/* 标题 */}
          <h1 className="text-5xl font-bold mb-2 tracking-tight"
            style={{ background: 'linear-gradient(135deg, #fff 30%, #e05a7a 100%)', WebkitBackgroundClip: 'text', WebkitTextFillColor: 'transparent' }}>
            分心有术
          </h1>

          {/* 模式选择卡片 */}
          <div className="flex gap-5 justify-center">
            <button
              onClick={() => { resizeWindow("controller"); setMode("controller"); }}
              className="group relative w-44 p-6 rounded-2xl text-left transition-all duration-300 hover:-translate-y-1"
              style={{
                background: 'rgba(255,255,255,0.04)',
                border: '1px solid rgba(255,255,255,0.08)',
                boxShadow: '0 4px 24px rgba(0,0,0,0.3)',
              }}
              onMouseEnter={e => (e.currentTarget.style.borderColor = 'rgba(224,90,122,0.5)')}
              onMouseLeave={e => (e.currentTarget.style.borderColor = 'rgba(255,255,255,0.08)')}
            >
              <div className="w-10 h-10 rounded-xl mb-4 flex items-center justify-center"
                style={{ background: 'linear-gradient(135deg, #e05a7a22, #e05a7a44)' }}>
                <svg className="w-5 h-5" style={{ color: '#e05a7a' }} fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                    d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />
                </svg>
              </div>
              <div className="text-white font-semibold mb-1">观看端</div>
              <div className="text-gray-500 text-xs leading-relaxed">接收查看</div>
              <div className="absolute bottom-4 right-4 opacity-0 group-hover:opacity-100 transition-opacity">
                <svg className="w-4 h-4" style={{ color: '#e05a7a' }} fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                </svg>
              </div>
            </button>

            <button
              onClick={() => { resizeWindow("agent"); setMode("agent"); }}
              className="group relative w-44 p-6 rounded-2xl text-left transition-all duration-300 hover:-translate-y-1"
              style={{
                background: 'rgba(255,255,255,0.04)',
                border: '1px solid rgba(255,255,255,0.08)',
                boxShadow: '0 4px 24px rgba(0,0,0,0.3)',
              }}
              onMouseEnter={e => (e.currentTarget.style.borderColor = 'rgba(224,90,122,0.5)')}
              onMouseLeave={e => (e.currentTarget.style.borderColor = 'rgba(255,255,255,0.08)')}
            >
              <div className="w-10 h-10 rounded-xl mb-4 flex items-center justify-center"
                style={{ background: 'linear-gradient(135deg, #e05a7a22, #e05a7a44)' }}>
                <svg className="w-5 h-5" style={{ color: '#e05a7a' }} fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                    d="M8 9l3 3-3 3m5 0h3M5 20h14a2 2 0 002-2V6a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" />
                </svg>
              </div>
              <div className="text-white font-semibold mb-1">分享端</div>
              <div className="text-gray-500 text-xs leading-relaxed">共享屏幕</div>
              <div className="absolute bottom-4 right-4 opacity-0 group-hover:opacity-100 transition-opacity">
                <svg className="w-4 h-4" style={{ color: '#e05a7a' }} fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                </svg>
              </div>
            </button>
          </div>

          <p className="text-gray-600 text-xs mt-10">© 2026 种庄稼的伯伯</p>
        </div>
      </div>
    );
  }

  if (mode === "agent") {
    return <AgentPage onBack={() => { resizeWindow("home"); setMode(null); }} autoConnect={AUTO_MODE === "agent" ? AUTO_AGENT_ADDRESS : undefined} />;
  }

  return <ControllerPage onBack={() => { resizeWindow("home"); setMode(null); }} autoStart={AUTO_MODE === "controller"} />;
}

export default App;
