import { useEffect, useState } from 'react';
import { ConnectionStatus as Status } from '../../types/agent';

interface ConnectionStatusProps {
  status: Status;
  address?: string;
  connectedAt?: string;
  error?: string;
  onDisconnect: () => void;
}

const useConnectionDuration = (connectedAt?: string): string => {
  const [duration, setDuration] = useState('');
  useEffect(() => {
    if (!connectedAt) { setDuration(''); return; }
    const update = () => {
      const diff = Math.floor((Date.now() - new Date(connectedAt).getTime()) / 1000);
      const h = Math.floor(diff / 3600), m = Math.floor((diff % 3600) / 60), s = diff % 60;
      setDuration(h > 0
        ? `${h}:${String(m).padStart(2,'0')}:${String(s).padStart(2,'0')}`
        : `${m}:${String(s).padStart(2,'0')}`);
    };
    update();
    const id = setInterval(update, 1000);
    return () => clearInterval(id);
  }, [connectedAt]);
  return duration;
};

const statusConfig = {
  [Status.Connecting]:    { text: '连接中',  color: '#f59e0b', dot: 'animate-blink' },
  [Status.Connected]:     { text: '已连接',  color: '#10b981', dot: '' },
  [Status.Disconnecting]: { text: '断开中',  color: '#f97316', dot: 'animate-blink' },
  [Status.Disconnected]:  { text: '未连接',  color: '#6b7280', dot: '' },
};

export function ConnectionStatus({ status, address, connectedAt, error, onDisconnect }: ConnectionStatusProps) {
  const duration = useConnectionDuration(connectedAt);
  const cfg = statusConfig[status] ?? statusConfig[Status.Disconnected];

  return (
    <div className="rounded-2xl p-6 space-y-4"
      style={{ background: 'rgba(255,255,255,0.04)', border: '1px solid rgba(255,255,255,0.08)' }}>

      <div className="flex items-center gap-3 mb-2">
        <div className="w-8 h-8 rounded-lg flex items-center justify-center"
          style={{ background: 'rgba(255,255,255,0.06)' }}>
          <svg className="w-4 h-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
              d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" />
          </svg>
        </div>
        <h2 className="text-base font-semibold text-white">连接状态</h2>
      </div>

      {/* 状态徽章 */}
      <div className="flex items-center gap-2.5 px-4 py-3 rounded-xl"
        style={{ background: `${cfg.color}15`, border: `1px solid ${cfg.color}30` }}>
        <div className={`relative w-2 h-2 rounded-full ${cfg.dot}`} style={{ background: cfg.color }}>
          {status === Status.Connected && (
            <div className="absolute inset-0 rounded-full animate-ping opacity-40" style={{ background: cfg.color }} />
          )}
        </div>
        <span className="text-sm font-medium" style={{ color: cfg.color }}>{cfg.text}</span>
      </div>

      {/* 连接信息 */}
      {address && (
        <div className="space-y-2.5">
          <div className="flex items-center justify-between py-2 border-b" style={{ borderColor: 'rgba(255,255,255,0.06)' }}>
            <span className="text-xs text-gray-500">Sharer 地址</span>
            <span className="text-sm text-white font-mono">{address}</span>
          </div>
          {duration && (
            <div className="flex items-center justify-between py-2">
              <span className="text-xs text-gray-500">连接时长</span>
              <span className="text-sm font-mono" style={{ color: '#e05a7a' }}>{duration}</span>
            </div>
          )}
        </div>
      )}

      {/* 错误信息 */}
      {error && (
        <div className="px-4 py-3 rounded-xl text-sm" style={{ background: '#e05a7a15', border: '1px solid #e05a7a30', color: '#e05a7a' }}>
          {error}
        </div>
      )}

      {/* 断开按钮 */}
      {(status === Status.Connected || status === Status.Connecting || status === Status.Disconnecting) && (
        <button onClick={onDisconnect} disabled={status === Status.Disconnecting}
          className="w-full py-2.5 rounded-xl text-sm font-semibold transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed"
          style={{ background: 'rgba(224,90,122,0.15)', border: '1px solid rgba(224,90,122,0.3)', color: '#e05a7a' }}
          onMouseEnter={e => { if (status !== Status.Disconnecting) e.currentTarget.style.background = 'rgba(224,90,122,0.25)'; }}
          onMouseLeave={e => { e.currentTarget.style.background = 'rgba(224,90,122,0.15)'; }}>
          {status === Status.Disconnecting ? '断开中...' : '断开连接'}
        </button>
      )}
    </div>
  );
}
