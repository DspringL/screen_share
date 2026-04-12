// 主控端页面

import React, { useState, useEffect, useCallback, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { GridView, FullscreenView, ConnectionList, SettingsPanel } from '../components/controller';
import { decodeFrameData, validateFrameData } from '../utils/frameDataProcessor';
import { DebugBar } from '../components/DebugBar';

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
  const [localIp, setLocalIp] = useState<string>('');
  const [copied, setCopied] = useState(false);
  const [streams, setStreams] = useState<VideoStream[]>([]);
  const [connections, setConnections] = useState<Connection[]>([]);
  const [fullscreenAgent, setFullscreenAgent] = useState<string | null>(null);
  const [showSettings, setShowSettings] = useState(false);
  const [showConnections, setShowConnections] = useState(false);
  const [showBackConfirm, setShowBackConfirm] = useState(false);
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
  /** GridView 中每个 agent 的 canvas 元素，全屏时直接复用 */
  const canvasRefMap = useRef<Map<string, HTMLCanvasElement>>(new Map());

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
      // 获取本机 IP 供分享端使用
      const ip = await invoke<string>('get_local_ip');
      setLocalIp(ip);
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
    <div className="h-screen flex flex-col text-white" style={{ background: '#0f0f13' }}>
      {/* 全屏视图 */}
      {fullscreenAgent && (
        <FullscreenView
          agentId={fullscreenAgent}
          displayName={streams.find(s => s.agentId === fullscreenAgent)?.displayName || fullscreenAgent}
          frameData={streams.find(s => s.agentId === fullscreenAgent)?.frameData}
          isKeyframe={streams.find(s => s.agentId === fullscreenAgent)?.isKeyframe}
          frameId={streams.find(s => s.agentId === fullscreenAgent)?.frameId}
          sourceCanvas={canvasRefMap.current.get(fullscreenAgent)}
          onExit={handleExitFullscreen}
        />
      )}

      {!fullscreenAgent && (
        <>
          {/* 顶部工具栏 */}
          <div className="flex-shrink-0 px-4 py-3 flex items-center justify-between"
            style={{ background: 'rgba(255,255,255,0.03)', borderBottom: '1px solid rgba(255,255,255,0.06)' }}>
            <div className="flex items-center gap-3">
              {onBack && (
                <button
                  onClick={() => {
                    if (serverRunning) {
                      setShowBackConfirm(true);
                    } else {
                      onBack();
                    }
                  }}
                  className="w-8 h-8 rounded-xl flex items-center justify-center transition-all hover:-translate-x-0.5"
                  style={{ background: 'rgba(255,255,255,0.06)', border: '1px solid rgba(255,255,255,0.1)' }}>
                  <svg className="w-4 h-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
                  </svg>
                </button>
              )}
              <div className="flex items-center gap-2">
                <div className="w-7 h-7 rounded-lg flex items-center justify-center"
                  style={{ background: 'linear-gradient(135deg, #e05a7a, #8b1a2a)' }}>
                  <svg className="w-4 h-4 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                      d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />
                  </svg>
                </div>
                <span className="text-sm font-semibold text-white">观看端</span>
              </div>
              {!serverRunning ? (
                <div className="flex items-center gap-2 ml-2">
                  <input type="number" value={serverPort}
                    onChange={(e) => setServerPort(Number(e.target.value))}
                    className="w-20 px-2 py-1.5 rounded-lg text-white text-xs text-center"
                    style={{ background: 'rgba(255,255,255,0.06)', border: '1px solid rgba(255,255,255,0.1)' }} />
                  <button onClick={handleStartServer}
                    className="px-3 py-1.5 rounded-lg text-xs font-medium text-white transition-all btn-primary">
                    启动服务器
                  </button>
                </div>
              ) : (
                <div className="flex items-center gap-2 ml-2">
                  <div className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs"
                    style={{ background: 'rgba(16,185,129,0.1)', border: '1px solid rgba(16,185,129,0.2)' }}>
                    <div className="w-1.5 h-1.5 rounded-full animate-pulse" style={{ background: '#10b981' }} />
                    <span style={{ color: '#10b981' }}>端口 {serverPort}</span>
                  </div>
                  {/* 本机 IP + 一键复制 */}
                  {localIp && (
                    <button
                      onClick={async () => {
                        const addr = `${localIp}:${serverPort}`;
                        await navigator.clipboard.writeText(addr);
                        setCopied(true);
                        setTimeout(() => setCopied(false), 2000);
                      }}
                      className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-mono transition-all"
                      style={{
                        background: copied ? 'rgba(16,185,129,0.15)' : 'rgba(255,255,255,0.06)',
                        border: `1px solid ${copied ? 'rgba(16,185,129,0.4)' : 'rgba(255,255,255,0.12)'}`,
                        color: copied ? '#10b981' : '#d1d5db',
                      }}
                      title="点击复制地址">
                      {copied ? (
                        <>
                          <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
                          </svg>
                          已复制
                        </>
                      ) : (
                        <>
                          <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                              d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                          </svg>
                          {localIp}:{serverPort}
                        </>
                      )}
                    </button>
                  )}
                  <button onClick={handleStopServer}
                    className="px-3 py-1.5 rounded-lg text-xs font-medium transition-all"
                    style={{ background: 'rgba(224,90,122,0.12)', border: '1px solid rgba(224,90,122,0.25)', color: '#e05a7a' }}>
                    停止
                  </button>
                </div>
              )}
            </div>
            <div className="flex items-center gap-2">
              <button onClick={() => setShowConnections(!showConnections)}
                className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium transition-all"
                style={{
                  background: showConnections ? 'rgba(224,90,122,0.15)' : 'rgba(255,255,255,0.06)',
                  border: `1px solid ${showConnections ? 'rgba(224,90,122,0.4)' : 'rgba(255,255,255,0.1)'}`,
                  color: showConnections ? '#e05a7a' : '#9ca3af',
                }}>
                <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                    d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0z" />
                </svg>
                {connections.length > 0 && (
                  <span className="px-1.5 py-0.5 rounded-full font-bold"
                    style={{ background: '#e05a7a', color: 'white', fontSize: '10px' }}>
                    {connections.length}
                  </span>
                )}
                连接
              </button>
              <button onClick={() => setShowSettings(!showSettings)}
                className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium transition-all"
                style={{
                  background: showSettings ? 'rgba(224,90,122,0.15)' : 'rgba(255,255,255,0.06)',
                  border: `1px solid ${showSettings ? 'rgba(224,90,122,0.4)' : 'rgba(255,255,255,0.1)'}`,
                  color: showSettings ? '#e05a7a' : '#9ca3af',
                }}>
                <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                    d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" /><circle cx="12" cy="12" r="3" />
                </svg>
                设置
              </button>
            </div>
          </div>

          {error && (
            <div className="mx-4 mt-2 px-4 py-2.5 rounded-xl text-sm flex items-center gap-2"
              style={{ background: 'rgba(224,90,122,0.1)', border: '1px solid rgba(224,90,122,0.25)', color: '#e05a7a' }}>
              <svg className="w-4 h-4 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
              </svg>
              {error}
            </div>
          )}

          {/* 返回确认弹窗 */}
          {showBackConfirm && (
            <div className="mx-4 mt-2 px-4 py-3 rounded-xl flex items-center justify-between gap-4"
              style={{ background: 'rgba(224,90,122,0.08)', border: '1px solid rgba(224,90,122,0.3)' }}>
              <span className="text-sm text-gray-300">
                {connections.length > 0
                  ? `当前有 ${connections.length} 个 Sharer 连接，停止服务器并返回？`
                  : '确认停止服务器并返回？'}
              </span>
              <div className="flex gap-2 flex-shrink-0">
                <button
                  onClick={async () => {
                    try { await invoke('stop_server'); } catch { /* ignore */ }
                    setServerRunning(false); setStreams([]); setConnections([]);
                    setShowBackConfirm(false);
                    onBack?.();
                  }}
                  className="px-3 py-1.5 rounded-lg text-xs font-medium text-white transition-all btn-primary">
                  确认返回
                </button>
                <button
                  onClick={() => setShowBackConfirm(false)}
                  className="px-3 py-1.5 rounded-lg text-xs font-medium text-gray-400 transition-all"
                  style={{ background: 'rgba(255,255,255,0.06)', border: '1px solid rgba(255,255,255,0.1)' }}>
                  取消
                </button>
              </div>
            </div>
          )}

          {(import.meta.env.DEV || import.meta.env.VITE_DEBUG_BUILD === 'true') && <DebugBar role="controller" />}

          <div className="flex-1 flex overflow-hidden">
            <div className="flex-1 overflow-hidden">
              <GridView streams={streams} onFullscreen={handleFullscreen} frameKeyframeMap={frameKeyframeMapRef} agentKeyframeRef={agentKeyframeRef} canvasRefMap={canvasRefMap} />
            </div>

            {(showConnections || showSettings) && (
              <div className="w-80 overflow-y-auto flex-shrink-0"
                style={{ background: 'rgba(255,255,255,0.02)', borderLeft: '1px solid rgba(255,255,255,0.06)' }}>
                <div className="p-4 space-y-4">
                  {showConnections && (
                    <div>
                      <h2 className="text-xs font-semibold text-gray-500 uppercase tracking-wider mb-3">连接列表</h2>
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
                      <h2 className="text-xs font-semibold text-gray-500 uppercase tracking-wider mb-3">设置</h2>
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
