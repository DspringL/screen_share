import { SessionRecord } from '../../types/agent';

interface SessionHistoryProps {
  history: SessionRecord[];
  onSelectAddress: (address: string) => void;
  onDeleteEntry?: (address: string) => void;
  onClearHistory?: () => void;
  disabled?: boolean;
}

const formatTime = (isoString: string): string => {
  const date = new Date(isoString);
  const diffMs = Date.now() - date.getTime();
  const diffMins = Math.floor(diffMs / 60000);
  const diffHours = Math.floor(diffMs / 3600000);
  const diffDays = Math.floor(diffMs / 86400000);
  if (diffMins < 1) return '刚刚';
  if (diffMins < 60) return `${diffMins} 分钟前`;
  if (diffHours < 24) return `${diffHours} 小时前`;
  if (diffDays < 7) return `${diffDays} 天前`;
  return date.toLocaleDateString('zh-CN', { month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit' });
};

export function SessionHistory({ history, onSelectAddress, onDeleteEntry, onClearHistory, disabled = false }: SessionHistoryProps) {
  return (
    <div className="rounded-2xl p-6"
      style={{ background: 'rgba(255,255,255,0.04)', border: '1px solid rgba(255,255,255,0.08)' }}>

      <div className="flex items-center justify-between mb-4">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 rounded-lg flex items-center justify-center"
            style={{ background: 'rgba(255,255,255,0.06)' }}>
            <svg className="w-4 h-4 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
          </div>
          <h2 className="text-base font-semibold text-white">连接历史</h2>
        </div>
        {onClearHistory && history.length > 0 && (
          <button onClick={onClearHistory} disabled={disabled}
            className="text-xs text-gray-500 hover:text-red-400 transition-colors disabled:opacity-50">
            清空
          </button>
        )}
      </div>

      {history.length === 0 ? (
        <div className="text-center py-10">
          <div className="w-12 h-12 rounded-2xl mx-auto mb-3 flex items-center justify-center"
            style={{ background: 'rgba(255,255,255,0.04)' }}>
            <svg className="w-6 h-6 text-gray-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5}
                d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10" />
            </svg>
          </div>
          <p className="text-gray-600 text-sm">暂无连接历史</p>
        </div>
      ) : (
        <div className="space-y-2">
          {history.map((record, index) => (
            <div key={`${record.address}-${index}`} className="relative group">
              <button
                onClick={() => onSelectAddress(record.address)}
                disabled={disabled}
                className="w-full text-left px-4 py-3 rounded-xl transition-all duration-200 disabled:opacity-50"
                style={{ background: 'rgba(255,255,255,0.03)', border: '1px solid rgba(255,255,255,0.06)' }}
                onMouseEnter={e => { e.currentTarget.style.borderColor = 'rgba(224,90,122,0.3)'; e.currentTarget.style.background = 'rgba(224,90,122,0.06)'; }}
                onMouseLeave={e => { e.currentTarget.style.borderColor = 'rgba(255,255,255,0.06)'; e.currentTarget.style.background = 'rgba(255,255,255,0.03)'; }}>
                <div className="flex items-center justify-between pr-5">
                  <div className="flex-1 min-w-0">
                    <p className="text-white text-sm font-mono truncate group-hover:text-pink-300 transition-colors">
                      {record.address}
                    </p>
                    <p className="text-gray-600 text-xs mt-0.5">{formatTime(record.lastConnected)}</p>
                  </div>
                  <svg className="w-4 h-4 text-gray-600 group-hover:text-pink-400 transition-colors flex-shrink-0 ml-3"
                    fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                  </svg>
                </div>
              </button>
              {/* 删除按钮，hover 时显示 */}
              {onDeleteEntry && (
                <button
                  onClick={() => onDeleteEntry(record.address)}
                  disabled={disabled}
                  className="absolute right-2 top-1/2 -translate-y-1/2 w-6 h-6 rounded-lg flex items-center justify-center
                    opacity-0 group-hover:opacity-100 transition-opacity duration-150 disabled:hidden"
                  style={{ background: 'rgba(224,90,122,0.15)', color: '#e05a7a' }}
                  title="删除此记录">
                  <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                  </svg>
                </button>
              )}
            </div>
          ))}
          <p className="text-gray-700 text-xs text-center pt-2">最多保存 10 条</p>
        </div>
      )}
    </div>
  );
}
