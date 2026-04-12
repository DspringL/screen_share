import { useState, useEffect } from 'react';

interface ConnectionInputProps {
  onConnect: (address: string, password?: string) => void;
  disabled?: boolean;
  initialAddress?: string;
}

const validateAddress = (address: string): boolean => {
  const pattern = /^([a-zA-Z0-9.-]+):(\d+)$/;
  const match = address.match(pattern);
  if (!match) return false;
  const port = parseInt(match[2], 10);
  return port > 0 && port <= 65535;
};

export function ConnectionInput({ onConnect, disabled = false, initialAddress = '' }: ConnectionInputProps) {
  const [address, setAddress] = useState(initialAddress);
  const [password, setPassword] = useState('');
  const [addressError, setAddressError] = useState('');
  const [showPassword, setShowPassword] = useState(false);

  useEffect(() => {
    if (initialAddress) { setAddress(initialAddress); setAddressError(''); }
  }, [initialAddress]);

  const handleConnect = () => {
    if (!address.trim()) { setAddressError('请输入 Viewer 地址'); return; }
    if (!validateAddress(address)) { setAddressError('格式：IP:端口，例如 192.168.1.10:8888'); return; }
    onConnect(address, password || undefined);
  };

  const handleKeyPress = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !disabled) handleConnect();
  };

  return (
    <div className="rounded-2xl p-6 space-y-4"
      style={{ background: 'rgba(255,255,255,0.04)', border: '1px solid rgba(255,255,255,0.08)' }}>

      <div className="flex items-center gap-3 mb-2">
        <div className="w-8 h-8 rounded-lg flex items-center justify-center"
          style={{ background: 'linear-gradient(135deg, #e05a7a33, #e05a7a55)' }}>
          <svg className="w-4 h-4" style={{ color: '#e05a7a' }} fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
              d="M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.899a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1" />
          </svg>
        </div>
        <h2 className="text-base font-semibold text-white">连接到 Viewer</h2>
      </div>

      {/* 地址输入 */}
      <div>
        <label className="block text-xs font-medium text-gray-400 mb-1.5">Viewer 地址</label>
        <input
          type="text"
          value={address}
          onChange={(e) => { setAddress(e.target.value); setAddressError(''); }}
          onKeyPress={handleKeyPress}
          disabled={disabled}
          placeholder="192.168.1.10:8888"
          className="w-full px-4 py-2.5 rounded-xl text-white text-sm placeholder-gray-600 transition-all duration-200 input-glow disabled:opacity-50"
          style={{
            background: 'rgba(255,255,255,0.06)',
            border: `1px solid ${addressError ? '#e05a7a' : 'rgba(255,255,255,0.1)'}`,
          }}
        />
        {addressError && <p className="mt-1.5 text-xs" style={{ color: '#e05a7a' }}>{addressError}</p>}
      </div>

      {/* 密码输入 */}
      <div>
        <label className="block text-xs font-medium text-gray-400 mb-1.5">密码（可选）</label>
        <div className="relative">
          <input
            type={showPassword ? 'text' : 'password'}
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            onKeyPress={handleKeyPress}
            disabled={disabled}
            placeholder="如有密码保护请填写"
            className="w-full px-4 py-2.5 pr-10 rounded-xl text-white text-sm placeholder-gray-600 transition-all duration-200 input-glow disabled:opacity-50"
            style={{ background: 'rgba(255,255,255,0.06)', border: '1px solid rgba(255,255,255,0.1)' }}
          />
          <button type="button" onClick={() => setShowPassword(!showPassword)}
            className="absolute right-3 top-1/2 -translate-y-1/2 text-gray-500 hover:text-gray-300 transition-colors">
            {showPassword
              ? <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13.875 18.825A10.05 10.05 0 0112 19c-4.478 0-8.268-2.943-9.543-7a9.97 9.97 0 011.563-3.029m5.858.908a3 3 0 114.243 4.243M9.878 9.878l4.242 4.242M9.88 9.88l-3.29-3.29m7.532 7.532l3.29 3.29M3 3l3.59 3.59m0 0A9.953 9.953 0 0112 5c4.478 0 8.268 2.943 9.543 7a10.025 10.025 0 01-4.132 5.411m0 0L21 21" /></svg>
              : <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" /><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z" /></svg>
            }
          </button>
        </div>
      </div>

      {/* 连接按钮 */}
      <button onClick={handleConnect} disabled={disabled}
        className="w-full py-3 rounded-xl text-white text-sm font-semibold transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed btn-primary">
        {disabled ? (
          <span className="flex items-center justify-center gap-2">
            <svg className="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
              <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"/>
              <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"/>
            </svg>
            连接中...
          </span>
        ) : '连接'}
      </button>
    </div>
  );
}
