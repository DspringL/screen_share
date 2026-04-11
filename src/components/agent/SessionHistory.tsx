import { SessionRecord } from '../../types/agent';

/**
 * 会话历史组件属性
 */
interface SessionHistoryProps {
  history: SessionRecord[];
  onSelectAddress: (address: string) => void;
  onClearHistory?: () => void;
  disabled?: boolean;
}

/**
 * 格式化时间显示
 */
const formatTime = (isoString: string): string => {
  const date = new Date(isoString);
  const now = new Date();
  const diffMs = now.getTime() - date.getTime();
  const diffMins = Math.floor(diffMs / 60000);
  const diffHours = Math.floor(diffMs / 3600000);
  const diffDays = Math.floor(diffMs / 86400000);

  if (diffMins < 1) {
    return '刚刚';
  } else if (diffMins < 60) {
    return `${diffMins} 分钟前`;
  } else if (diffHours < 24) {
    return `${diffHours} 小时前`;
  } else if (diffDays < 7) {
    return `${diffDays} 天前`;
  } else {
    // 显示具体日期
    return date.toLocaleDateString('zh-CN', {
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
      hour: '2-digit',
      minute: '2-digit',
    });
  }
};

/**
 * 会话历史列表组件
 * 
 * 功能：
 * - 显示历史连接地址列表（最多 10 条）
 * - 显示最后连接时间
 * - 点击选择历史地址
 * - 清空历史功能
 */
export function SessionHistory({
  history,
  onSelectAddress,
  onClearHistory,
  disabled = false,
}: SessionHistoryProps) {
  if (history.length === 0) {
    return (
      <div className="bg-gray-800 rounded-lg p-6">
        <h2 className="text-xl font-semibold text-white mb-4">连接历史</h2>
        <div className="text-center py-8">
          <p className="text-gray-500 text-sm">暂无连接历史</p>
        </div>
      </div>
    );
  }

  return (
    <div className="bg-gray-800 rounded-lg p-6">
      <div className="flex items-center justify-between mb-4">
        <h2 className="text-xl font-semibold text-white">连接历史</h2>
        {onClearHistory && (
          <button
            onClick={onClearHistory}
            disabled={disabled}
            className="text-sm text-gray-400 hover:text-red-400 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
          >
            清空历史
          </button>
        )}
      </div>

      <div className="space-y-2">
        {history.map((record, index) => (
          <button
            key={`${record.address}-${index}`}
            onClick={() => onSelectAddress(record.address)}
            disabled={disabled}
            className="w-full text-left p-3 bg-gray-700 hover:bg-gray-600 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed group"
          >
            <div className="flex items-center justify-between">
              <div className="flex-1 min-w-0">
                <p className="text-white font-mono text-sm truncate group-hover:text-green-400 transition-colors">
                  {record.address}
                </p>
                <p className="text-gray-400 text-xs mt-1">
                  {formatTime(record.lastConnected)}
                </p>
              </div>
              <svg
                className="w-5 h-5 text-gray-500 group-hover:text-green-400 transition-colors flex-shrink-0 ml-2"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M9 5l7 7-7 7"
                />
              </svg>
            </div>
          </button>
        ))}
      </div>

      <p className="text-gray-500 text-xs mt-4 text-center">
        最多保存 10 条历史记录
      </p>
    </div>
  );
}
