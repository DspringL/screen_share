// 主控端页面

import React, { useState, useEffect, useCallback, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { GridView, FullscreenView, ConnectionList, SettingsPanel } from '../components/controller';
import { decodeFrameData, validateFrameData } from '../utils/frameDataProcessor';

interface VideoStream {
  agentId: string;
  displayName: string;
  frameData?: Uint8Array;
  isKeyframe?: boolean;
  frameId?: number; // 递增 ID，确保每帧都触发解码
}

interface Connection {
  agentId: string;
  address: string;
  displayName: string;
  status: 'Connected' | 'PendingAuth' | 'Disconnecting';
  connectedAt: string;
}

interface Settings {
  qualityLevel: 'Smooth' | 'Balanced' | 'Original';
  acceptanceMode: 'Auto' | 'Manual';
  passwordEnabled: boolean;
}

/**
 * 主控端页面
 * 
 * 主控端的主界面，包含网格视图、连接管理和设置
 */
export const ControllerPage: React.FC<{ onBack?: () => void; autoStart?: boolean }> = ({ onBack, autoStart }) => {
  const [serverRunning, setServerRunning] = useState(false);
  const [serverPort, setServerPort] = useState(8888);
  const [streams, setStreams] = useState<VideoStream[]>([]);
  const [connections, setConnections] = useState<Connection[]>([]);
  const [fullscreenAgent, setFullscreenAgent] = useState<string | null>(null);
  const [showSettings, setShowSettings] = useState(false);
  const [showConnections, setShowConnections] = useState(false);
  const [settings, setSettings] = useState<Settings>({
    qualityLevel: 'Balanced',
    acceptanceMode: 'Auto',
    passwordEnabled: false,
  });
  const [error, setError] = useState<string | null>(null);
  // 全局帧 ID 计数器，确保每帧都能触发 VideoCell 的解码 useEffect
  const frameIdRef = useRef(0);
  // 用 ref 存储每帧的 isKeyframe，避免被 refreshConnections 的 setStreams 覆盖
  const frameKeyframeMapRef = useRef<Map<number, boolean>>(new Map());
  // 每个 agent 最新的关键帧数据，VideoCell 挂载时直接使用
  const agentKeyframeRef = useRef<Map<string, { data: Uint8Array; frameId: number }>>(new Map());

  // 日志收集器 - 支持按钮导出
  const logsRef = useRef<string[]>([]);
  const [showDebugBar, setShowDebugBar] = useState(true);

  const [exportStatus, setExportStatus] = useState<string>('');

  const exportLogs = useCallback(async () => {
    try {
      const content = logsRef.current.join('\n');
      const savedPath = await invoke<string>('save_log_file', { content });
      console.info(`[LogExport] Saved ${logsRef.current.length} lines to: ${savedPath}`);
      setExportStatus(`✅ 已保存到桌面: ${savedPath.split('/').pop()}`);
      setTimeout(() => setExportStatus(''), 5000);
    } catch (e) {
      console.error('[LogExport] Failed to save log:', e);
      setExportStatus(`❌ 保存失败: ${e}`);
      setTimeout(() => setExportStatus(''), 5000);
    }
  }, []);

  const toggleDevtools = useCallback(async () => {
    try {
      await invoke('toggle_devtools');
    } catch (e) {
      console.warn('toggle_devtools not available:', e);
    }
  }, []);

  useEffect(() => {
    const logs = logsRef.current;
    const origLog = console.log.bind(console);
    const origInfo = console.info.bind(console);
    const origWarn = console.warn.bind(console);
    const origError = console.error.bind(console);
    const ts = () => {
      const now = new Date();
      // 本地时区完整日期时间
      const pad = (n: number) => String(n).padStart(2, '0');
      return `${now.getFullYear()}-${pad(now.getMonth()+1)}-${pad(now.getDate())} ${pad(now.getHours())}:${pad(now.getMinutes())}:${pad(now.getSeconds())}.${String(now.getMilliseconds()).padStart(3,'0')}`;
    };

    console.log = (...args) => { logs.push(`[${ts()}] LOG   ${args.join(' ')}`); origLog(...args); };
    console.info = (...args) => { logs.push(`[${ts()}] INFO  ${args.join(' ')}`); origInfo(...args); };
    console.warn = (...args) => { logs.push(`[${ts()}] WARN  ${args.join(' ')}`); origWarn(...args); };
    console.error = (...args) => { logs.push(`[${ts()}] ERROR ${args.join(' ')}`); origError(...args); };

    return () => {
      console.log = origLog; console.info = origInfo;
      console.warn = origWarn; console.error = origError;
    };
  }, []);

  // 自动测试模式：自动启动服务器（防止 StrictMode 双重触发）
  const autoStartedRef = useRef(false);
  useEffect(() => {
    if (autoStart && !autoStartedRef.current) {
      autoStartedRef.current = true;
      console.log('[AutoTest] 自动启动主控端服务器...');
      handleStartServer();
    }
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [autoStart]);

  // 启动服务器
  const handleStartServer = async () => {
    try {
      setError(null);
      await invoke('start_server', { port: serverPort });
      setServerRunning(true);
      console.log('Server started on port', serverPort);
    } catch (err) {
      const errMsg = String(err);
      // 端口已被占用说明服务器已在运行（热重载场景），直接标记为运行中
      if (errMsg.includes('Address already in use') || errMsg.includes('os error 48')) {
        console.log('[AutoTest] Server already running on port', serverPort, '(hot reload)');
        setServerRunning(true);
        setError(null);
      } else {
        setError(`启动服务器失败: ${err}`);
        console.error('Failed to start server:', err);
      }
    }
  };

  // 停止服务器
  const handleStopServer = async () => {
    try {
      setError(null);
      await invoke('stop_server');
      setServerRunning(false);
      setStreams([]);
      setConnections([]);
      console.log('Server stopped');
    } catch (err) {
      setError(`停止服务器失败: ${err}`);
      console.error('Failed to stop server:', err);
    }
  };

  // 断开被控端
  const handleDisconnect = async (agentId: string) => {
    try {
      setError(null);
      await invoke('disconnect_agent', { agentId });
      console.log('Disconnected agent:', agentId);
    } catch (err) {
      setError(`断开连接失败: ${err}`);
      console.error('Failed to disconnect agent:', err);
    }
  };

  // 编辑别名
  const handleEditAlias = async (agentId: string, currentAlias: string) => {
    const newAlias = prompt('输入新别名:', currentAlias);
    if (newAlias && newAlias !== currentAlias) {
      try {
        setError(null);
        await invoke('set_alias', { agentId, alias: newAlias });
        // 更新本地显示名称
        setConnections(prev => prev.map(conn => 
          conn.agentId === agentId ? { ...conn, displayName: newAlias } : conn
        ));
        setStreams(prev => prev.map(stream =>
          stream.agentId === agentId ? { ...stream, displayName: newAlias } : stream
        ));
        console.log('Alias updated for agent:', agentId);
      } catch (err) {
        setError(`设置别名失败: ${err}`);
        console.error('Failed to set alias:', err);
      }
    }
  };

  // 接受待处理的连接
  const handleAccept = async (agentId: string) => {
    try {
      setError(null);
      await invoke('accept_pending_request', { agentId });
      console.log('Accepted pending request:', agentId);
    } catch (err) {
      setError(`接受连接失败: ${err}`);
      console.error('Failed to accept request:', err);
    }
  };

  // 拒绝待处理的连接
  const handleReject = async (agentId: string) => {
    const reason = prompt('输入拒绝原因:', '连接被拒绝');
    if (reason) {
      try {
        setError(null);
        await invoke('reject_pending_request', { agentId, reason });
        console.log('Rejected pending request:', agentId);
      } catch (err) {
        setError(`拒绝连接失败: ${err}`);
        console.error('Failed to reject request:', err);
      }
    }
  };

  // 设置画质级别
  const handleQualityChange = async (level: 'Smooth' | 'Balanced' | 'Original') => {
    try {
      setError(null);
      await invoke('set_quality_level', { level });
      setSettings(prev => ({ ...prev, qualityLevel: level }));
      console.log('Quality level set to:', level);
    } catch (err) {
      setError(`设置画质失败: ${err}`);
      console.error('Failed to set quality level:', err);
    }
  };

  // 设置接受模式
  const handleAcceptanceModeChange = async (mode: 'Auto' | 'Manual') => {
    try {
      setError(null);
      await invoke('set_acceptance_mode', { mode });
      setSettings(prev => ({ ...prev, acceptanceMode: mode }));
      console.log('Acceptance mode set to:', mode);
    } catch (err) {
      setError(`设置接受模式失败: ${err}`);
      console.error('Failed to set acceptance mode:', err);
    }
  };

  // 设置密码保护
  const handlePasswordChange = async (enabled: boolean, password?: string) => {
    try {
      setError(null);
      await invoke('set_password', { password: password || '' });
      setSettings(prev => ({ ...prev, passwordEnabled: enabled }));
      console.log('Password protection:', enabled ? 'enabled' : 'disabled');
    } catch (err) {
      setError(`设置密码失败: ${err}`);
      console.error('Failed to set password:', err);
    }
  };

  // 全屏显示
  const handleFullscreen = (agentId: string) => {
    setFullscreenAgent(agentId);
  };

  // 退出全屏
  const handleExitFullscreen = () => {
    setFullscreenAgent(null);
  };

  // 刷新连接列表
  const refreshConnections = useCallback(async () => {
    if (!serverRunning) return;
    
    try {
      console.log('[RefreshConnections] Fetching connected agents...');
      const conns = await invoke<Connection[]>('get_connected_agents');
      
      setConnections(conns);
      
      // 更新视频流列表 - 只包含已连接的被控端
      const connectedAgents = conns.filter(c => c.status === 'Connected');
      console.log('[RefreshConnections] Connected agents:', connectedAgents);
      
      setStreams(prev => {
        // 保留现有的帧数据和 frameId，只更新连接信息（displayName 等）
        const newStreams = connectedAgents.map(c => {
          const existing = prev.find(s => s.agentId === c.agentId);
          return {
            agentId: c.agentId,
            displayName: c.displayName,
            frameData: existing?.frameData,
            isKeyframe: existing?.isKeyframe,
            frameId: existing?.frameId,  // ← 必须保留 frameId，否则解码 useEffect 不会触发
          };
        });
        
        return newStreams;
      });
    } catch (err) {
      console.error('Failed to refresh connections:', err);
    }
  }, [serverRunning]);

  // 监听连接事件
  useEffect(() => {
    const unlistenConnected = listen<string>('agent-connected', (event) => {
      const agentId = event.payload;
      console.log(`[AgentConnected] Agent connected: ${agentId}, immediately adding stream`);
      
      // 立即添加 stream，不等 refreshConnections 的异步查询
      // 确保 VideoCell 在关键帧到达前就已挂载
      setStreams(prev => {
        if (prev.some(s => s.agentId === agentId)) return prev;
        console.log(`[AgentConnected] Creating stream for ${agentId}`);
        return [...prev, { agentId, displayName: agentId }];
      });
      
      // 同时刷新连接列表获取完整信息（别名等）
      refreshConnections();
    });

    const unlistenDisconnected = listen('agent-disconnected', (event) => {
      console.log('Agent disconnected:', event.payload);
      refreshConnections();
    });

    // 监听帧数据，更新 streams 中的 frameData
    const unlistenFrame = listen<{ agentId: string; frameData: string; isKeyframe: boolean; encoding: string }>(
      'frame-received',
      (event) => {
        const { agentId, frameData, isKeyframe } = event.payload;
        
        // 解码 base64 数据
        try {
          const bytes = decodeFrameData(frameData);
          
          // 跳过空帧
          if (bytes.length === 0) {
            return;
          }
          
          // 验证帧数据格式
          if (!validateFrameData(bytes)) {
            console.error(`[FrameReceived] Invalid frame data format for agent ${agentId}, length=${bytes.length}`);
            return;
          }

          // 递增帧 ID，确保每帧都触发 VideoCell 的 useEffect
          const currentFrameId = ++frameIdRef.current;
          
          // 把 isKeyframe 存入 map，VideoCell 通过 frameId 查询，避免被 refreshConnections 覆盖
          frameKeyframeMapRef.current.set(currentFrameId, isKeyframe);
          // 清理旧记录，只保留最近 200 帧
          if (frameKeyframeMapRef.current.size > 200) {
            const oldestKey = frameKeyframeMapRef.current.keys().next().value;
            if (oldestKey !== undefined) frameKeyframeMapRef.current.delete(oldestKey);
          }
          
          // 缓存每个 agent 的最新关键帧，供 VideoCell 挂载时使用
          if (isKeyframe) {
            agentKeyframeRef.current.set(agentId, { data: bytes, frameId: currentFrameId });
          }
          
          if (isKeyframe) {
            console.log(`[FrameReceived] ✅ Keyframe for agent ${agentId}, size: ${bytes.length}B, frameId: ${currentFrameId}`);
          }
          
          setStreams(prev => {
            const streamExists = prev.some(s => s.agentId === agentId);
            if (!streamExists) {
              if (isKeyframe) {
                console.log(`[FrameReceived] Auto-creating stream for new agent ${agentId} on keyframe`);
                return [...prev, {
                  agentId,
                  displayName: agentId,
                  frameData: bytes,
                  isKeyframe,
                  frameId: currentFrameId,
                }];
              }
              return prev;
            }
            return prev.map(s =>
              s.agentId === agentId 
                ? { ...s, frameData: bytes, isKeyframe, frameId: currentFrameId } 
                : s
            );
          });
        } catch (error) {
          console.error('[FrameReceived] Failed to decode frame data:', error);
        }
      }
    );

    return () => {
      unlistenConnected.then(fn => fn());
      unlistenDisconnected.then(fn => fn());
      unlistenFrame.then(fn => fn());
    };
  }, [refreshConnections]);

  // 定期刷新连接列表
  useEffect(() => {
    if (!serverRunning) return;

    const interval = setInterval(refreshConnections, 2000);
    return () => clearInterval(interval);
  }, [serverRunning, refreshConnections]);

  // ESC 键退出全屏
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && fullscreenAgent) {
        handleExitFullscreen();
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [fullscreenAgent]);

  return (
    <div className="h-screen flex flex-col bg-gray-900 text-white">
      {/* 全屏视图 - 最高优先级 */}
      {fullscreenAgent && (
        <FullscreenView
          agentId={fullscreenAgent}
          displayName={
            streams.find(s => s.agentId === fullscreenAgent)?.displayName || fullscreenAgent
          }
          frameData={streams.find(s => s.agentId === fullscreenAgent)?.frameData}
          isKeyframe={streams.find(s => s.agentId === fullscreenAgent)?.isKeyframe}
          onExit={handleExitFullscreen}
        />
      )}

      {/* 正常界面 - 全屏时完全隐藏 */}
      {!fullscreenAgent && (
        <>
          {/* 顶部工具栏 */}
          <div className="bg-gray-800 border-b border-gray-700 p-4">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-4">
                {onBack && !serverRunning && (
                  <button
                    onClick={onBack}
                    className="p-2 text-gray-400 hover:text-white hover:bg-gray-700 rounded-lg transition-colors"
                    title="返回模式选择"
                  >
                    <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
                    </svg>
                  </button>
                )}
                <h1 className="text-xl font-bold">屏幕共享 - 主控端</h1>
                
                {!serverRunning ? (
                  <div className="flex items-center gap-2">
                    <input
                      type="number"
                      value={serverPort}
                      onChange={(e) => setServerPort(Number(e.target.value))}
                      className="px-3 py-1 bg-gray-700 rounded border border-gray-600 w-24"
                      placeholder="端口"
                    />
                    <button
                      onClick={handleStartServer}
                      className="px-4 py-2 bg-green-600 hover:bg-green-700 rounded transition-colors"
                    >
                      启动服务器
                    </button>
                  </div>
                ) : (
                  <div className="flex items-center gap-2">
                    <span className="text-green-500">● 运行中 (端口 {serverPort})</span>
                    <button
                      onClick={handleStopServer}
                      className="px-4 py-2 bg-red-600 hover:bg-red-700 rounded transition-colors"
                    >
                      停止服务器
                    </button>
                  </div>
                )}
              </div>

              <div className="flex items-center gap-2">
                <button
                  onClick={() => setShowConnections(!showConnections)}
                  className={`px-4 py-2 rounded transition-colors ${
                    showConnections ? 'bg-blue-600' : 'bg-gray-700 hover:bg-gray-600'
                  }`}
                >
                  连接列表 ({connections.length})
                </button>
                <button
                  onClick={() => setShowSettings(!showSettings)}
                  className={`px-4 py-2 rounded transition-colors ${
                    showSettings ? 'bg-blue-600' : 'bg-gray-700 hover:bg-gray-600'
                  }`}
                >
                  设置
                </button>
              </div>
            </div>

            {/* 错误提示 */}
            {error && (
              <div className="mt-2 p-2 bg-red-900 border border-red-700 rounded text-sm">
                {error}
              </div>
            )}

            {/* 调试工具栏 */}
            {showDebugBar && (
              <div className="mt-2 flex flex-col gap-1">
                <div className="flex items-center gap-2 p-1.5 bg-gray-700 rounded text-xs text-gray-300">
                  <span className="text-yellow-400 font-mono">🔧 调试</span>
                  <button
                    onClick={exportLogs}
                    className="px-2 py-0.5 bg-blue-700 hover:bg-blue-600 rounded text-white transition-colors"
                    title="导出日志到桌面"
                  >
                    📥 导出日志
                  </button>
                  <button
                    onClick={() => { logsRef.current = []; setExportStatus('已清空'); setTimeout(() => setExportStatus(''), 2000); }}
                    className="px-2 py-0.5 bg-gray-600 hover:bg-gray-500 rounded transition-colors"
                    title="清空日志缓存"
                  >
                    🗑 清空
                  </button>
                  <button
                    onClick={toggleDevtools}
                    className="px-2 py-0.5 bg-gray-600 hover:bg-gray-500 rounded transition-colors"
                    title="切换开发者工具（Console）"
                  >
                    🖥 Console
                  </button>
                  <span className="text-gray-500">|</span>
                  <span className="text-gray-400 font-mono">{logsRef.current.length} 条</span>
                  <button
                    onClick={() => setShowDebugBar(false)}
                    className="ml-auto px-1.5 py-0.5 text-gray-500 hover:text-gray-300 transition-colors"
                    title="隐藏调试栏"
                  >
                    ✕
                  </button>
                </div>
                {exportStatus && (
                  <div className="px-2 py-1 bg-gray-800 rounded text-xs text-green-400 font-mono">
                    {exportStatus}
                  </div>
                )}
              </div>
            )}
          </div>

          {/* 主内容区域 */}
          <div className="flex-1 flex overflow-hidden">
            {/* 网格视图 */}
            <div className="flex-1">
              <GridView streams={streams} onFullscreen={handleFullscreen} frameKeyframeMap={frameKeyframeMapRef} agentKeyframeRef={agentKeyframeRef} />
            </div>

            {/* 侧边栏 */}
            {(showConnections || showSettings) && (
              <div className="w-96 bg-gray-800 border-l border-gray-700 overflow-y-auto">
                <div className="p-4">
                  {showConnections && (
                    <div className="mb-6">
                      <h2 className="text-lg font-semibold mb-4">连接列表</h2>
                      <ConnectionList
                        connections={connections}
                        onDisconnect={handleDisconnect}
                        onEditAlias={handleEditAlias}
                        onAccept={settings.acceptanceMode === 'Manual' ? handleAccept : undefined}
                        onReject={settings.acceptanceMode === 'Manual' ? handleReject : undefined}
                      />
                    </div>
                  )}

                  {showSettings && (
                    <div>
                      <h2 className="text-lg font-semibold mb-4">设置</h2>
                      <SettingsPanel
                        qualityLevel={settings.qualityLevel}
                        acceptanceMode={settings.acceptanceMode}
                        passwordEnabled={settings.passwordEnabled}
                        onQualityChange={handleQualityChange}
                        onAcceptanceModeChange={handleAcceptanceModeChange}
                        onPasswordChange={handlePasswordChange}
                      />
                    </div>
                  )}
                </div>
              </div>
            )}
          </div>
        </>
      )}
    </div>
  );
};
