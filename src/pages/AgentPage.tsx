import { useState, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { ConnectionInput } from '../components/agent/ConnectionInput';
import { ConnectionStatus } from '../components/agent/ConnectionStatus';
import { SessionHistory } from '../components/agent/SessionHistory';
import { ConnectionStatus as Status, SessionRecord, ConnectionInfo } from '../types/agent';
import { DebugBar } from '../components/DebugBar';

export function AgentPage({ onBack, autoConnect }: { onBack?: () => void; autoConnect?: string }) {
  const [connectionStatus, setConnectionStatus] = useState<Status>(Status.Disconnected);
  const [currentAddress, setCurrentAddress] = useState<string>();
  const [connectedAt, setConnectedAt] = useState<string>();
  const [error, setError] = useState<string>();
  // 错误自动消失的定时器
  const errorTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  // 设置错误并在 4 秒后自动清除
  const showError = (msg: string) => {
    setError(msg);
    if (errorTimerRef.current) clearTimeout(errorTimerRef.current);
    errorTimerRef.current = setTimeout(() => setError(undefined), 4000);
  };

  useEffect(() => () => {
    if (errorTimerRef.current) clearTimeout(errorTimerRef.current);
  }, []);
  const [sessionHistory, setSessionHistory] = useState<SessionRecord[]>([]);
  const [selectedAddress, setSelectedAddress] = useState<string>('');

  const handleBack = async () => {
    if (!onBack) return;
    const connected = connectionStatus === Status.Connected || connectionStatus === Status.Disconnecting;
    if (connected) {
      // Tauri 不支持 window.confirm，直接断开再返回
      try { await invoke('disconnect'); } catch (e) { console.warn('断开连接失败，仍然返回:', e); }
    }
    onBack();
  };

  useEffect(() => {
    loadConnectionStatus();
    loadSessionHistory();
    const unlistenStatus = listen<ConnectionInfo>('connection-status-changed', (event) => {
      const info = event.payload;
      setConnectionStatus(info.status as Status);
      setCurrentAddress(info.address);
      setConnectedAt(info.connectedAt);
      if (info.error) showError(info.error);
    });
    const unlistenError = listen<ConnectionInfo>('connection-error', (event) => {
      const info = event.payload;
      if (info.error) showError(info.error);
      if (info.status) setConnectionStatus(info.status as Status);    });
    return () => {
      unlistenStatus.then(fn => fn());
      unlistenError.then(fn => fn());
    };
  }, []);

  const loadConnectionStatus = async () => {
    try {
      const info = await invoke<ConnectionInfo>('get_connection_status');
      setConnectionStatus(info.status as Status);
      setCurrentAddress(info.address);
      setConnectedAt(info.connectedAt);
      setError(info.error);
    } catch (err) { console.error('加载连接状态失败:', err); }
  };

  const loadSessionHistory = async () => {
    try {
      const history = await invoke<SessionRecord[]>('get_session_history');
      setSessionHistory(history);
    } catch (err) { console.error('加载会话历史失败:', err); setSessionHistory([]); }
  };

  const handleConnect = async (address: string, password?: string) => {
    setConnectionStatus(Status.Connecting);
    setCurrentAddress(address);
    setError(undefined);  // 清除旧错误
    try {
      await invoke('connect', { address, password: password || null });
      await loadSessionHistory();
    } catch (err) {
      setConnectionStatus(Status.Disconnected);
      setCurrentAddress(undefined);
      const msg = typeof err === 'string' ? err : (err instanceof Error ? err.message : '连接失败，请检查地址和网络');
      showError(msg);
    }
  };

  useEffect(() => {
    if (!autoConnect) return;
    const timer = setTimeout(() => handleConnect(autoConnect), 2000);
    return () => clearTimeout(timer);
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [autoConnect]);

  const handleDisconnect = async () => {
    setConnectionStatus(Status.Disconnecting);
    setError(undefined);
    try {
      await invoke('disconnect');
    } catch (err) {
      showError(typeof err === 'string' ? err : '断开连接失败');
      setConnectionStatus(Status.Disconnected);
      setCurrentAddress(undefined);
      setConnectedAt(undefined);
    }
  };

  const handleClearHistory = async () => {
    try {
      await invoke('clear_session_history');
      setSessionHistory([]);  // 直接清空本地状态，不等后端刷新
      console.log('会话历史已清空');
    } catch (err) {
      console.error('清空历史失败:', err);
      showError(typeof err === 'string' ? err : '清空历史失败');
    }
  };

  const handleDeleteEntry = async (address: string) => {
    try {
      await invoke('remove_session_history', { address });
      setSessionHistory(prev => prev.filter(r => r.address !== address));
    } catch (err) {
      console.error('删除历史失败:', err);
      showError(typeof err === 'string' ? err : '删除失败');
    }
  };

  const isConnecting = connectionStatus === Status.Connecting;
  const isConnected = connectionStatus === Status.Connected || connectionStatus === Status.Disconnecting;

  return (
    <div className="h-screen overflow-y-auto" style={{ background: 'radial-gradient(ellipse at 50% 0%, #1a0a10 0%, #0f0f13 60%)' }}>
      {/* 顶部光晕 */}
      <div className="fixed top-0 left-1/2 -translate-x-1/2 w-[500px] h-[200px] rounded-full opacity-15 blur-3xl pointer-events-none"
        style={{ background: 'radial-gradient(circle, #e05a7a 0%, transparent 70%)' }} />

      <div className="relative z-10 max-w-4xl mx-auto px-6 py-8">
        {/* 顶部导航 */}
        <div className="flex items-center gap-4 mb-8 animate-fade-in-up">
          {onBack && (
            <button onClick={handleBack}
              className="w-9 h-9 rounded-xl flex items-center justify-center transition-all duration-200 hover:-translate-x-0.5"
              style={{ background: 'rgba(255,255,255,0.06)', border: '1px solid rgba(255,255,255,0.1)' }}>
              <svg className="w-4 h-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
              </svg>
            </button>
          )}
          <div>
            <h1 className="text-2xl font-bold text-white">分享端</h1>
            <p className="text-gray-500 text-sm">共享您的屏幕给观看端</p>
          </div>
        </div>

        {/* 调试工具栏 */}
        {(import.meta.env.DEV || import.meta.env.VITE_DEBUG_BUILD === 'true') && <DebugBar role="agent" showMockCapture />}

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
          <div className="space-y-5 animate-fade-in-up" style={{ animationDelay: '0.05s' }}>
            {/* 错误提示（始终显示，不依赖连接状态） */}
            {error && (
              <div className="flex items-start gap-2.5 px-4 py-3 rounded-xl text-sm"
                style={{ background: 'rgba(224,90,122,0.1)', border: '1px solid rgba(224,90,122,0.3)', color: '#e05a7a' }}>
                <svg className="w-4 h-4 flex-shrink-0 mt-0.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                    d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                </svg>
                <span>{error}</span>
              </div>
            )}

            {!isConnected && (
              <ConnectionInput onConnect={handleConnect} disabled={isConnecting} initialAddress={selectedAddress} />
            )}
            {(isConnected || isConnecting) && (
              <ConnectionStatus status={connectionStatus} address={currentAddress}
                connectedAt={connectedAt} error={error} onDisconnect={handleDisconnect} />
            )}
          </div>
          <div className="animate-fade-in-up" style={{ animationDelay: '0.1s' }}>
            <SessionHistory history={sessionHistory} onSelectAddress={setSelectedAddress}
              onDeleteEntry={handleDeleteEntry}
              onClearHistory={handleClearHistory} disabled={isConnecting} />
          </div>
        </div>
      </div>
    </div>
  );
}
