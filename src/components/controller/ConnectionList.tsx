// 连接列表组件 - 显示已连接的被控端列表

import React from 'react';

interface Connection {
  agentId: string;
  address: string;
  displayName: string;
  status: 'Connected' | 'PendingAuth' | 'Disconnecting';
  connectedAt: string;
}

interface ConnectionListProps {
  connections: Connection[];
  onDisconnect: (agentId: string) => void;
  onEditAlias: (agentId: string, currentAlias: string) => void;
  onAccept?: (agentId: string) => void;
  onReject?: (agentId: string) => void;
}

/**
 * 连接列表组件
 * 
 * 显示所有已连接的被控端，支持断开连接和编辑别名
 */
export const ConnectionList: React.FC<ConnectionListProps> = ({ 
  connections, 
  onDisconnect,
  onEditAlias,
  onAccept,
  onReject,
}) => {
  const getStatusColor = (status: string) => {
    switch (status) {
      case 'Connected':
        return 'text-green-500';
      case 'PendingAuth':
        return 'text-yellow-500';
      case 'Disconnecting':
        return 'text-red-500';
      default:
        return 'text-gray-500';
    }
  };

  const getStatusText = (status: string) => {
    switch (status) {
      case 'Connected':
        return '已连接';
      case 'PendingAuth':
        return '等待确认';
      case 'Disconnecting':
        return '断开中';
      default:
        return '未知';
    }
  };

  if (connections.length === 0) {
    return (
      <div className="text-center text-gray-400 py-8">
        <p>暂无连接</p>
      </div>
    );
  }

  return (
    <div className="space-y-2">
      {connections.map((conn) => (
        <div
          key={conn.agentId}
          className="bg-gray-800 rounded-lg p-4 border border-gray-700 hover:border-gray-600 transition-colors"
        >
          <div className="flex items-start justify-between">
            <div className="flex-1">
              {/* 显示名称 */}
              <div className="flex items-center gap-2 mb-1">
                <h3 className="text-white font-medium">{conn.displayName}</h3>
                <button
                  onClick={() => onEditAlias(conn.agentId, conn.displayName)}
                  className="text-gray-400 hover:text-blue-400 transition-colors"
                  title="编辑别名"
                >
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z" />
                  </svg>
                </button>
              </div>
              
              {/* 地址和状态 */}
              <div className="text-sm text-gray-400 space-y-1">
                {(() => {
                  // address 格式：IP:port（如 127.0.0.1:54321）
                  const lastColon = conn.address.lastIndexOf(':');
                  const ip = lastColon > 0 ? conn.address.substring(0, lastColon) : conn.address;
                  const port = lastColon > 0 ? conn.address.substring(lastColon + 1) : '—';
                  const isUnknown = conn.address.startsWith('unknown:');
                  return (
                    <>
                      <p>用户名: <span className="text-white">{conn.displayName !== conn.agentId ? conn.displayName : conn.agentId.split('-cli-')[0]}</span></p>
                      {!isUnknown && <p>IP: <span className="text-white">{ip}</span> &nbsp;端口: <span className="text-white">{port}</span></p>}
                    </>
                  );
                })()}
                <p className="flex items-center gap-2">
                  状态:
                  <span className={getStatusColor(conn.status)}>
                    {getStatusText(conn.status)}
                  </span>
                </p>
                <p>连接时间: {new Date(conn.connectedAt).toLocaleString('zh-CN')}</p>
              </div>
            </div>
            
            {/* 操作按钮 */}
            <div className="flex flex-col gap-2">
              {conn.status === 'PendingAuth' && onAccept && onReject ? (
                <>
                  <button
                    onClick={() => onAccept(conn.agentId)}
                    className="px-3 py-1 bg-green-600 hover:bg-green-700 text-white rounded text-sm transition-colors"
                  >
                    接受
                  </button>
                  <button
                    onClick={() => onReject(conn.agentId)}
                    className="px-3 py-1 bg-red-600 hover:bg-red-700 text-white rounded text-sm transition-colors"
                  >
                    拒绝
                  </button>
                </>
              ) : (
                <button
                  onClick={() => onDisconnect(conn.agentId)}
                  className="px-3 py-1 bg-red-600 hover:bg-red-700 text-white rounded text-sm transition-colors"
                  disabled={conn.status === 'Disconnecting'}
                >
                  断开
                </button>
              )}
            </div>
          </div>
        </div>
      ))}
    </div>
  );
};
