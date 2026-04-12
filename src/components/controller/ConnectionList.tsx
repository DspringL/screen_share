// 连接列表组件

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

const statusConfig = {
  Connected:    { text: '已连接', color: '#10b981' },
  PendingAuth:  { text: '等待确认', color: '#f59e0b' },
  Disconnecting:{ text: '断开中', color: '#f97316' },
};

export const ConnectionList: React.FC<ConnectionListProps> = ({
  connections, onDisconnect, onEditAlias, onAccept, onReject,
}) => {
  if (connections.length === 0) {
    return (
      <div className="text-center py-10">
        <div className="w-12 h-12 rounded-2xl mx-auto mb-3 flex items-center justify-center"
          style={{ background: 'rgba(255,255,255,0.04)' }}>
          <svg className="w-6 h-6 text-gray-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5}
              d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0z" />
          </svg>
        </div>
        <p className="text-gray-600 text-sm">暂无连接</p>
      </div>
    );
  }

  return (
    <div className="space-y-2">
      {connections.map((conn) => {
        const cfg = statusConfig[conn.status] ?? { text: '未知', color: '#6b7280' };
        const lastColon = conn.address.lastIndexOf(':');
        const ip = lastColon > 0 ? conn.address.substring(0, lastColon) : conn.address;
        const port = lastColon > 0 ? conn.address.substring(lastColon + 1) : '—';
        const isUnknown = conn.address.startsWith('unknown:');

        return (
          <div key={conn.agentId} className="rounded-xl p-4 transition-all duration-200"
            style={{ background: 'rgba(255,255,255,0.04)', border: '1px solid rgba(255,255,255,0.08)' }}>
            <div className="flex items-start justify-between gap-3">
              <div className="flex-1 min-w-0">
                {/* 名称行 */}
                <div className="flex items-center gap-2 mb-2">
                  <div className="w-2 h-2 rounded-full flex-shrink-0" style={{ background: cfg.color }} />
                  <span className="text-white text-sm font-medium truncate">{conn.displayName}</span>
                  <button onClick={() => onEditAlias(conn.agentId, conn.displayName)}
                    className="text-gray-600 hover:text-pink-400 transition-colors flex-shrink-0">
                    <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                        d="M15.232 5.232l3.536 3.536m-2.036-5.036a2.5 2.5 0 113.536 3.536L6.5 21.036H3v-3.572L16.732 3.732z" />
                    </svg>
                  </button>
                </div>

                {/* 详情 */}
                <div className="space-y-1 text-xs text-gray-500">
                  {!isUnknown && <p>IP: <span className="text-gray-400 font-mono">{ip}</span> · 端口: <span className="text-gray-400 font-mono">{port}</span></p>}
                  <p>状态: <span style={{ color: cfg.color }}>{cfg.text}</span></p>
                  <p>连接于: {new Date(conn.connectedAt).toLocaleString('zh-CN')}</p>
                </div>
              </div>

              {/* 操作按钮 */}
              <div className="flex flex-col gap-1.5 flex-shrink-0">
                {conn.status === 'PendingAuth' && onAccept && onReject ? (
                  <>
                    <button onClick={() => onAccept(conn.agentId)}
                      className="px-3 py-1.5 rounded-lg text-xs font-medium transition-all duration-200"
                      style={{ background: 'rgba(16,185,129,0.15)', border: '1px solid rgba(16,185,129,0.3)', color: '#10b981' }}>
                      接受
                    </button>
                    <button onClick={() => onReject(conn.agentId)}
                      className="px-3 py-1.5 rounded-lg text-xs font-medium transition-all duration-200"
                      style={{ background: 'rgba(224,90,122,0.15)', border: '1px solid rgba(224,90,122,0.3)', color: '#e05a7a' }}>
                      拒绝
                    </button>
                  </>
                ) : (
                  <button onClick={() => onDisconnect(conn.agentId)}
                    disabled={conn.status === 'Disconnecting'}
                    className="px-3 py-1.5 rounded-lg text-xs font-medium transition-all duration-200 disabled:opacity-50"
                    style={{ background: 'rgba(224,90,122,0.15)', border: '1px solid rgba(224,90,122,0.3)', color: '#e05a7a' }}>
                    断开
                  </button>
                )}
              </div>
            </div>
          </div>
        );
      })}
    </div>
  );
};
