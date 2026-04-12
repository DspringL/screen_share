import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { ConnectionInput } from '../components/agent/ConnectionInput';
import { ConnectionStatus } from '../components/agent/ConnectionStatus';
import { SessionHistory } from '../components/agent/SessionHistory';
import { ConnectionStatus as Status, SessionRecord, ConnectionInfo } from '../types/agent';
import { DebugBar } from '../components/DebugBar';

/**
 * 被控端主页面
 * 
 * 整合三个核心组件：
 * - ConnectionInput: 连接输入界面
 * - ConnectionStatus: 连接状态显示
 * - SessionHistory: 会话历史列表
 */
export function AgentPage({ onBack, autoConnect }: { onBack?: () => void; autoConnect?: string }) {
  // 连接状态管理
  const [connectionStatus, setConnectionStatus] = useState<Status>(Status.Disconnected);
  const [currentAddress, setCurrentAddress] = useState<string>();
  const [connectedAt, setConnectedAt] = useState<string>();
  const [error, setError] = useState<string>();

  // 会话历史管理
  const [sessionHistory, setSessionHistory] = useState<SessionRecord[]>([]);

  // 历史记录选择的地址（用于自动填充）
  const [selectedAddress, setSelectedAddress] = useState<string>('');

  /**
   * 带确认的返回处理：有连接时提示断开
   */
  const handleBack = async () => {
    if (!onBack) return;
    const connected = connectionStatus === Status.Connected || connectionStatus === Status.Disconnecting;
    if (connected) {
      const confirmed = window.confirm('当前已连接到主控端，确认断开连接并返回吗？');
      if (!confirmed) return;
      try {
        await invoke('disconnect');
      } catch (e) {
        console.warn('断开连接失败，仍然返回:', e);
      }
    }
    onBack();
  };

  /**
   * 初始化：加载连接状态和会话历史
   */
  useEffect(() => {
    // 加载初始连接状态
    loadConnectionStatus();

    // 加载会话历史
    loadSessionHistory();

    // 监听连接状态变化事件
    const unlistenStatus = listen<ConnectionInfo>('connection-status-changed', (event) => {
      const info = event.payload;
      setConnectionStatus(info.status as Status);
      setCurrentAddress(info.address);
      setConnectedAt(info.connectedAt);
      if (info.error) {
        setError(info.error);
      }
    });

    // 监听连接错误事件
    const unlistenError = listen<ConnectionInfo>('connection-error', (event) => {
      const info = event.payload;
      setError(info.error);
      // 错误时重置为断开状态
      if (info.status) {
        setConnectionStatus(info.status as Status);
      }
    });

    // 清理监听器
    return () => {
      unlistenStatus.then(fn => fn());
      unlistenError.then(fn => fn());
    };
  }, []);

  /**
   * 加载当前连接状态
   */
  const loadConnectionStatus = async () => {
    try {
      const info = await invoke<ConnectionInfo>('get_connection_status');
      setConnectionStatus(info.status as Status);
      setCurrentAddress(info.address);
      setConnectedAt(info.connectedAt);
      setError(info.error);
    } catch (err) {
      console.error('加载连接状态失败:', err);
      // 失败时保持默认的断开状态
    }
  };

  /**
   * 加载会话历史
   */
  const loadSessionHistory = async () => {
    try {
      const history = await invoke<SessionRecord[]>('get_session_history');
      setSessionHistory(history);
    } catch (err) {
      console.error('加载会话历史失败:', err);
      setSessionHistory([]);
    }
  };

  /**
   * 处理连接请求
   */
  const handleConnect = async (address: string, password?: string) => {
    console.log('连接到:', address, '密码:', password ? '***' : '无');
    
    setConnectionStatus(Status.Connecting);
    setCurrentAddress(address);
    setError(undefined);

    try {
      await invoke('connect', { address, password: password || null });
      // 连接成功后，状态会通过事件更新
      // 重新加载会话历史（新地址会被添加）
      await loadSessionHistory();
    } catch (err) {
      // 连接失败
      setConnectionStatus(Status.Disconnected);
      setError(typeof err === 'string' ? err : '连接失败');
      console.error('连接失败:', err);
    }
  };

  // 自动测试模式：延迟 2 秒后自动连接（等待主控端服务器就绪）
  useEffect(() => {
    if (!autoConnect) return;
    console.log('[AutoTest] 将在 2 秒后自动连接到:', autoConnect);
    const timer = setTimeout(() => {
      console.log('[AutoTest] 开始自动连接...');
      handleConnect(autoConnect);
    }, 2000);
    return () => clearTimeout(timer);
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [autoConnect]);

  /**
   * 处理断开连接
   */
  const handleDisconnect = async () => {
    console.log('断开连接');
    
    setConnectionStatus(Status.Disconnecting);
    setError(undefined);

    try {
      await invoke('disconnect');
      // 断开成功后，状态会通过事件更新
    } catch (err) {
      setError(typeof err === 'string' ? err : '断开连接失败');
      console.error('断开连接失败:', err);
      // 即使失败也尝试重置状态
      setConnectionStatus(Status.Disconnected);
      setCurrentAddress(undefined);
      setConnectedAt(undefined);
    }
  };

  /**
   * 处理选择历史地址
   */
  const handleSelectAddress = (address: string) => {
    console.log('选择历史地址:', address);
    // 设置选中的地址，会自动填充到 ConnectionInput
    setSelectedAddress(address);
  };

  /**
   * 处理清空历史
   */
  const handleClearHistory = async () => {
    console.log('清空历史');
    try {
      await invoke('clear_session_history');
      // 清空成功后重新加载历史
      await loadSessionHistory();
    } catch (err) {
      console.error('清空历史失败:', err);
      setError(typeof err === 'string' ? err : '清空历史失败');
    }
  };

  const isConnecting = connectionStatus === Status.Connecting;
  const isConnected = connectionStatus === Status.Connected || connectionStatus === Status.Disconnecting;

  return (
    <div className="min-h-screen bg-gray-900 p-8">
      <div className="max-w-4xl mx-auto">
        {/* 页面标题 */}
        <div className="mb-8 flex items-center gap-4">
          {onBack && (
            <button
              onClick={handleBack}
              className="p-2 text-gray-400 hover:text-white hover:bg-gray-700 rounded-lg transition-colors"
              title="返回模式选择"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
              </svg>
            </button>
          )}
          <div>
            <h1 className="text-3xl font-bold text-white mb-1">被控端</h1>
            <p className="text-gray-400">连接到主控端以共享您的屏幕</p>
          </div>
        </div>

        {/* 调试工具栏（开发模式或 debug 构建时显示） */}
        {(import.meta.env.DEV || import.meta.env.VITE_DEBUG_BUILD === 'true') && <DebugBar role="agent" showMockCapture />}

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
          {/* 左侧：连接输入和状态 */}
          <div className="space-y-6">
            {!isConnected && (
              <ConnectionInput
                onConnect={handleConnect}
                disabled={isConnecting}
                initialAddress={selectedAddress}
              />
            )}
            
            {(isConnected || isConnecting) && (
              <ConnectionStatus
                status={connectionStatus}
                address={currentAddress}
                connectedAt={connectedAt}
                error={error}
                onDisconnect={handleDisconnect}
              />
            )}
          </div>

          {/* 右侧：会话历史 */}
          <div>
            <SessionHistory
              history={sessionHistory}
              onSelectAddress={handleSelectAddress}
              onClearHistory={handleClearHistory}
              disabled={isConnecting}
            />
          </div>
        </div>
      </div>
    </div>
  );
}
