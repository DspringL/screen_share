// 调试工具栏组件（仅开发模式）
// 主控端和被控端通用，通过 role 参数区分日志文件名

import { useState, useRef, useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface DebugBarProps {
  role: 'controller' | 'agent';
  /** 是否显示模拟画面切换（仅被控端） */
  showMockCapture?: boolean;
}

export function DebugBar({ role, showMockCapture = false }: DebugBarProps) {
  // 用 ref 指向当前日志数组，清空时替换为新数组
  const logsArrayRef = useRef<string[]>([]);
  const [logCount, setLogCount] = useState(0);
  const [status, setStatus] = useState('');
  const [visible, setVisible] = useState(true);
  const [isMock, setIsMock] = useState(false); // 模拟画面状态
  const roleLabel = role === 'controller' ? 'Viewer' : 'Sharer';
  const roleColor = role === 'controller' ? 'text-blue-400' : 'text-green-400';

  useEffect(() => {
    const origLog   = console.log.bind(console);
    const origInfo  = console.info.bind(console);
    const origWarn  = console.warn.bind(console);
    const origError = console.error.bind(console);
    const origDebug = console.debug.bind(console);

    const ts = () => {
      const now = new Date();
      const pad = (n: number) => String(n).padStart(2, '0');
      return `${now.getFullYear()}-${pad(now.getMonth()+1)}-${pad(now.getDate())} `
           + `${pad(now.getHours())}:${pad(now.getMinutes())}:${pad(now.getSeconds())}`
           + `.${String(now.getMilliseconds()).padStart(3,'0')}`;
    };

    // 每次 push 都通过 logsArrayRef.current 写入，确保清空后写入新数组
    const push = (level: string, args: unknown[]) => {
      logsArrayRef.current.push(`[${ts()}] ${level} ${args.join(' ')}`);
    };

    console.log   = (...a) => { push('LOG  ', a); origLog(...a); };
    console.info  = (...a) => { push('INFO ', a); origInfo(...a); };
    console.warn  = (...a) => { push('WARN ', a); origWarn(...a); };
    console.error = (...a) => { push('ERROR', a); origError(...a); };
    console.debug = (...a) => { push('DEBUG', a); origDebug(...a); };

    origInfo(`[DebugBar] Logger started for role: ${role}`);

    // 每 500ms 同步一次计数到 state
    const timer = setInterval(() => {
      setLogCount(logsArrayRef.current.length);
    }, 500);

    return () => {
      clearInterval(timer);
      console.log   = origLog;
      console.info  = origInfo;
      console.warn  = origWarn;
      console.error = origError;
      console.debug = origDebug;
    };
  }, [role]);

  const exportLogs = useCallback(async () => {
    try {
      const header = [
        `# ScreenShare 调试日志`,
        `# 角色: ${roleLabel}`,
        `# 导出时间: ${new Date().toLocaleString('zh-CN')}`,
        `# 日志条数: ${logsArrayRef.current.length}`,
        '',
      ].join('\n');
      const content = header + logsArrayRef.current.join('\n');
      const savedPath = await invoke<string>('save_log_file', { content, role });
      const filename = savedPath.split('/').pop() ?? savedPath;
      setStatus(`✅ 已保存: ${filename}`);
      setTimeout(() => setStatus(''), 6000);
    } catch (e) {
      setStatus(`❌ 保存失败: ${e}`);
      setTimeout(() => setStatus(''), 6000);
    }
  }, [role, roleLabel]);

  const clearLogs = useCallback(() => {
    // 替换为新数组，console 拦截器下次写入时会写入新数组
    logsArrayRef.current = [];
    setLogCount(0);
    setStatus('🗑 已清空');
    setTimeout(() => setStatus(''), 2000);
  }, []);

  const toggleDevtools = useCallback(async () => {
    try {
      await invoke('toggle_devtools');
    } catch {
      // 生产模式下不可用
    }
  }, []);

  const toggleMock = useCallback(async () => {
    const next = !isMock;
    try {
      await invoke('set_mock_capture', { mock: next });
      setIsMock(next);
      setStatus(next ? '🎭 已切换为模拟画面' : '🖥 已切换为真实屏幕');
      setTimeout(() => setStatus(''), 3000);
    } catch (e) {
      setStatus(`❌ 切换失败: ${e}`);
      setTimeout(() => setStatus(''), 3000);
    }
  }, [isMock]);

  if (!visible) {
    return (
      <button
        onClick={() => setVisible(true)}
        className="fixed bottom-2 right-2 px-2 py-1 bg-gray-800 hover:bg-gray-700 text-yellow-400 text-xs rounded border border-gray-600 z-50"
        title="显示调试工具栏"
      >
        🔧
      </button>
    );
  }

  return (
    <div className="flex flex-col gap-1 mt-2">
      <div className="flex items-center gap-2 px-2 py-1.5 bg-gray-800 border border-gray-600 rounded text-xs">
        <span className={`font-mono font-bold ${roleColor}`}>🔧 {roleLabel}调试</span>
        <span className="text-gray-600">|</span>

        <button
          onClick={exportLogs}
          className="px-2 py-0.5 bg-blue-700 hover:bg-blue-600 rounded text-white transition-colors"
          title={`导出${roleLabel}日志到桌面`}
        >
          📥 导出日志
        </button>

        <button
          onClick={clearLogs}
          className="px-2 py-0.5 bg-gray-600 hover:bg-gray-500 rounded text-gray-200 transition-colors"
          title="清空日志缓存"
        >
          🗑 清空
        </button>

        <button
          onClick={toggleDevtools}
          className="px-2 py-0.5 bg-gray-600 hover:bg-gray-500 rounded text-gray-200 transition-colors"
          title="切换开发者工具"
        >
          🖥 Console
        </button>

        {/* 模拟画面切换（仅被控端） */}
        {showMockCapture && (
          <button
            onClick={toggleMock}
            className={`px-2 py-0.5 rounded text-xs font-mono transition-colors ${
              isMock
                ? 'bg-yellow-600 hover:bg-yellow-500 text-white'
                : 'bg-gray-600 hover:bg-gray-500 text-gray-200'
            }`}
            title={isMock ? '当前：模拟画面（点击切换为真实屏幕）' : '当前：真实屏幕（点击切换为模拟画面）'}
          >
            {isMock ? '🎭 模拟画面' : '📷 真实屏幕'}
          </button>
        )}

        <span className="text-gray-600">|</span>
        <span className="text-gray-400 font-mono">{logCount} 条</span>

        <button
          onClick={() => setVisible(false)}
          className="ml-auto text-gray-500 hover:text-gray-300 px-1 transition-colors"
          title="隐藏调试栏"
        >
          ✕
        </button>
      </div>

      {status && (
        <div className="px-2 py-1 bg-gray-900 border border-gray-700 rounded text-xs font-mono text-green-400">
          {status}
        </div>
      )}
    </div>
  );
}
