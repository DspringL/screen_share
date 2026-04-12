import { useState, useEffect } from 'react';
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
  const [sessionHistory, setSessionHistory] = useState<SessionRecord[]>([]);
  const [selectedAddress, setSelectedAddress] = useState<string>('');

  const handleBack = async () => {
    if (!onBack) return;
    const connected = connectionStatus === Status.Connected || connectionStatus === Status.Disconnecting;
    if (connected) {
      const confirmed = window.confirm('当前已连接到主控端，确认断开连接并返回吗？');
      if (!confirmed) return;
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
      if (info.error) setError(info.error);
    });
    const unlistenError = listen<ConnectionInfo>('connection-error', (event) => {
      const info = event.payload;
      setError(info.error);
      if (info.status) setConnectionStatus(info.status as Status);
    });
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
    setError(undefined);
    try {
      await invoke('connect', { address, password: password || null });
      await loadSessionHistory();
    } catch (err) {
      setConnectionStatus(Status.Disconnected);
      setError(typeof err === 'string' ? err : '连接失败');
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
      setError(typeof err === 'string' ? err : '断开连接失败');
      setConnectionStatus(Status.Disconnected);
      setCurrentAddress(undefined);
      setConnectedAt(undefined);
    }
  };

  const handleClearHistory = async () => {
    try {
      await invoke('clear_session_history');
      await loadSessionHistory();
    } catch (err) {
      setError(typeof err === 'string' ? err : '清空历史失败');
    }
  };

  const isConnecting = connectionStatus === Status.Connecting;
  const isConnected = connectionStatus === Status.Connected || connectionStatus === Status.Disconnecting;

  return (
    <div className="min-h-screen" style={{ background: 'radial-gradient(ellipse at 50% 0%, #1a0a10 0%, #0f0f13 60%)' }}>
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
            <h1 className="text-2xl font-bold text-white">被控端</h1>
            <p className="text-gray-500 text-sm">共享您的屏幕给主控端</p>
          </div>
        </div>

        {/* 调试工具栏 */}
        {(import.meta.env.DEV || import.meta.env.VITE_DEBUG_BUILD === 'true') && <DebugBar role="agent" showMockCapture />}

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
          <div className="space-y-5 animate-fade-in-up" style={{ animationDelay: '0.05s' }}>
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
              onClearHistory={handleClearHistory} disabled={isConnecting} />
          </div>
        </div>
      </div>
    </div>
  );
}
