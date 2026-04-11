import { useState, useEffect } from 'react';

/**
 * 连接输入组件属性
 */
interface ConnectionInputProps {
  onConnect: (address: string, password?: string) => void;
  disabled?: boolean;
  initialAddress?: string; // 初始地址（用于历史记录选择）
}

/**
 * 验证地址格式（IP:端口 或 主机名:端口）
 */
const validateAddress = (address: string): boolean => {
  // 匹配 IP:端口 或 主机名:端口 格式
  const pattern = /^([a-zA-Z0-9.-]+):(\d+)$/;
  const match = address.match(pattern);
  
  if (!match) return false;
  
  const port = parseInt(match[2], 10);
  return port > 0 && port <= 65535;
};

/**
 * 连接输入界面组件
 * 
 * 功能：
 * - 主控端地址输入（IP:端口 或 主机名:端口）
 * - 密码输入（可选）
 * - 地址格式验证
 * - 连接按钮
 */
export function ConnectionInput({ onConnect, disabled = false, initialAddress = '' }: ConnectionInputProps) {
  const [address, setAddress] = useState(initialAddress);
  const [password, setPassword] = useState('');
  const [addressError, setAddressError] = useState('');

  // 当 initialAddress 变化时更新地址
  useEffect(() => {
    if (initialAddress) {
      setAddress(initialAddress);
      setAddressError('');
    }
  }, [initialAddress]);

  const handleAddressChange = (value: string) => {
    setAddress(value);
    setAddressError('');
  };

  const handleConnect = () => {
    // 验证地址格式
    if (!address.trim()) {
      setAddressError('请输入主控端地址');
      return;
    }

    if (!validateAddress(address)) {
      setAddressError('地址格式无效，请使用 IP:端口 或 主机名:端口 格式（例如：192.168.1.10:8888）');
      return;
    }

    // 调用连接回调
    onConnect(address, password || undefined);
  };

  const handleKeyPress = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !disabled) {
      handleConnect();
    }
  };

  return (
    <div className="bg-gray-800 rounded-lg p-6 space-y-4">
      <h2 className="text-xl font-semibold text-white mb-4">连接到主控端</h2>
      
      {/* 地址输入 */}
      <div>
        <label htmlFor="address" className="block text-sm font-medium text-gray-300 mb-2">
          主控端地址
        </label>
        <input
          id="address"
          type="text"
          value={address}
          onChange={(e) => handleAddressChange(e.target.value)}
          onKeyPress={handleKeyPress}
          disabled={disabled}
          placeholder="例如：192.168.1.10:8888"
          className={`w-full px-4 py-2 bg-gray-700 border rounded-lg text-white placeholder-gray-500 focus:outline-none focus:ring-2 focus:ring-green-500 disabled:opacity-50 disabled:cursor-not-allowed ${
            addressError ? 'border-red-500' : 'border-gray-600'
          }`}
        />
        {addressError && (
          <p className="mt-2 text-sm text-red-400">{addressError}</p>
        )}
      </div>

      {/* 密码输入 */}
      <div>
        <label htmlFor="password" className="block text-sm font-medium text-gray-300 mb-2">
          密码（可选）
        </label>
        <input
          id="password"
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          onKeyPress={handleKeyPress}
          disabled={disabled}
          placeholder="如果主控端设置了密码保护"
          className="w-full px-4 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white placeholder-gray-500 focus:outline-none focus:ring-2 focus:ring-green-500 disabled:opacity-50 disabled:cursor-not-allowed"
        />
      </div>

      {/* 连接按钮 */}
      <button
        onClick={handleConnect}
        disabled={disabled}
        className="w-full px-6 py-3 bg-green-600 hover:bg-green-700 disabled:bg-gray-600 disabled:cursor-not-allowed text-white font-semibold rounded-lg transition-colors focus:outline-none focus:ring-2 focus:ring-green-500 focus:ring-offset-2 focus:ring-offset-gray-800"
      >
        {disabled ? '连接中...' : '连接'}
      </button>
    </div>
  );
}
