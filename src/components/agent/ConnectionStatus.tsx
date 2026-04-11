import { useEffect, useState } from 'react';
import { ConnectionStatus as Status } from '../../types/agent';

/**
 * 连接状态组件属性
 */
interface ConnectionStatusProps {
  status: Status;
  address?: string;
  connectedAt?: string; // ISO 8601 格式
  error?: string;
  onDisconnect: () => void;
}

/**
 * 计算连接时长
 */
const useConnectionDuration = (connectedAt?: string): string => {
  const [duration, setDuration] = useState('');

  useEffect(() => {
    if (!connectedAt) {
      setDuration('');
      return;
    }

    const updateDuration = () => {
      const start = new Date(connectedAt).getTime();
      const now = Date.now();
      const diff = Math.floor((now - start) / 1000); // 秒

      const hours = Math.floor(diff / 3600);
      const minutes = Math.floor((diff % 3600) / 60);
      const seconds = diff % 60;

      if (hours > 0) {
        setDuration(`${hours}:${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`);
      } else {
        setDuration(`${minutes}:${seconds.toString().padStart(2, '0')}`);
      }
    };

    updateDuration();
    const interval = setInterval(updateDuration, 1000);

    return () => clearInterval(interval);
  }, [connectedAt]);

  return duration;
};

/**
 * 获取状态显示文本和样式
 */
const getStatusDisplay = (status: Status) => {
  switch (status) {
    case Status.Connecting:
      return {
        text: '连接中',
        color: 'text-yellow-400',
        bgColor: 'bg-yellow-400/10',
        icon: '⟳',
      };
    case Status.Connected:
      return {
        text: '已连接',
        color: 'text-green-400',
        bgColor: 'bg-green-400/10',
        icon: '●',
      };
    case Status.Disconnecting:
      return {
        text: '断开中',
        color: 'text-orange-400',
        bgColor: 'bg-orange-400/10',
        icon: '⟳',
      };
    case Status.Disconnected:
    default:
      return {
        text: '未连接',
        color: 'text-gray-400',
        bgColor: 'bg-gray-400/10',
        icon: '○',
      };
  }
};

/**
 * 连接状态显示组件
 * 
 * 功能：
 * - 显示当前连接状态（连接中、已连接、断开中、已断开）
 * - 显示主控端地址
 * - 显示连接时长（实时更新）
 * - 断开连接按钮
 * - 错误消息显示
 */
export function ConnectionStatus({
  status,
  address,
  connectedAt,
  error,
  onDisconnect,
}: ConnectionStatusProps) {
  const duration = useConnectionDuration(connectedAt);
  const statusDisplay = getStatusDisplay(status);

  return (
    <div className="bg-gray-800 rounded-lg p-6">
      <h2 className="text-xl font-semibold text-white mb-4">连接状态</h2>

      {/* 状态指示器 */}
      <div className="flex items-center space-x-3 mb-4">
        <div className={`flex items-center space-x-2 px-3 py-2 rounded-lg ${statusDisplay.bgColor}`}>
          <span className={`text-lg ${statusDisplay.color}`}>{statusDisplay.icon}</span>
          <span className={`font-medium ${statusDisplay.color}`}>{statusDisplay.text}</span>
        </div>
      </div>

      {/* 连接信息 */}
      {address && (
        <div className="space-y-3 mb-4">
          <div className="flex items-start">
            <span className="text-gray-400 text-sm w-24 flex-shrink-0">主控端：</span>
            <span className="text-white text-sm font-mono">{address}</span>
          </div>
          
          {duration && (
            <div className="flex items-start">
              <span className="text-gray-400 text-sm w-24 flex-shrink-0">连接时长：</span>
              <span className="text-white text-sm font-mono">{duration}</span>
            </div>
          )}
        </div>
      )}

      {/* 错误消息 */}
      {error && (
        <div className="mb-4 p-3 bg-red-500/10 border border-red-500/30 rounded-lg">
          <p className="text-red-400 text-sm">{error}</p>
        </div>
      )}

      {/* 断开按钮 */}
      {(status === Status.Connected || status === Status.Connecting || status === Status.Disconnecting) && (
        <button
          onClick={onDisconnect}
          disabled={status === Status.Disconnecting}
          className="w-full px-6 py-3 bg-red-600 hover:bg-red-700 disabled:bg-gray-600 disabled:cursor-not-allowed text-white font-semibold rounded-lg transition-colors focus:outline-none focus:ring-2 focus:ring-red-500 focus:ring-offset-2 focus:ring-offset-gray-800"
        >
          {status === Status.Disconnecting ? '断开中...' : '断开连接'}
        </button>
      )}
    </div>
  );
}
