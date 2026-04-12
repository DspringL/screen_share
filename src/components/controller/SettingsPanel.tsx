// 设置面板组件 - 主控端设置

import React, { useState } from 'react';

interface SettingsPanelProps {
  qualityLevel: 'Smooth' | 'Balanced' | 'Original';
  acceptanceMode: 'Auto' | 'Manual';
  passwordEnabled: boolean;
  onQualityChange: (level: 'Smooth' | 'Balanced' | 'Original') => void;
  onAcceptanceModeChange: (mode: 'Auto' | 'Manual') => void;
  onPasswordChange: (enabled: boolean, password?: string) => void;
}

/**
 * 设置面板组件
 * 
 * 提供画质、接受模式和密码保护等设置
 */
export const SettingsPanel: React.FC<SettingsPanelProps> = ({
  qualityLevel,
  acceptanceMode,
  passwordEnabled,
  onQualityChange,
  onAcceptanceModeChange,
  onPasswordChange,
}) => {
  const [showPasswordInput, setShowPasswordInput] = useState(false);
  const [password, setPassword] = useState('');

  const handlePasswordToggle = () => {
    if (passwordEnabled) {
      // 禁用密码保护
      onPasswordChange(false);
      setPassword('');
    } else {
      // 显示密码输入框
      setShowPasswordInput(true);
    }
  };

  const handlePasswordSubmit = () => {
    if (password.trim()) {
      onPasswordChange(true, password);
      setShowPasswordInput(false);
      setPassword('');
    }
  };

  return (
    <div className="space-y-6">
      {/* 画质级别设置 */}
      <div>
        <h3 className="text-white font-medium mb-3">画质级别</h3>
        <div className="space-y-2">
          {[
            { value: 'Smooth', label: '流畅', desc: '低画质，低带宽' },
            { value: 'Balanced', label: '均衡', desc: '中等画质，适中带宽' },
            { value: 'Original', label: '原画', desc: '高画质，高带宽' },
          ].map((option) => (
            <label
              key={option.value}
              className="flex items-center gap-3 p-3 bg-gray-800 rounded-lg cursor-pointer hover:bg-gray-750 transition-colors"
            >
              <input
                type="radio"
                name="quality"
                value={option.value}
                checked={qualityLevel === option.value}
                onChange={(e) => onQualityChange(e.target.value as 'Smooth' | 'Balanced' | 'Original')}
                className="w-4 h-4 text-blue-600"
              />
              <div className="flex-1">
                <div className="text-white">{option.label}</div>
                <div className="text-sm text-gray-400">{option.desc}</div>
              </div>
            </label>
          ))}
        </div>
      </div>

      {/* 接受模式设置 */}
      <div>
        <h3 className="text-white font-medium mb-3">连接接受模式</h3>
        <div className="space-y-2">
          {[
            { value: 'Auto', label: '自动接受', desc: '自动接受所有连接请求' },
            { value: 'Manual', label: '手动确认', desc: '需要手动确认每个连接' },
          ].map((option) => (
            <label
              key={option.value}
              className="flex items-center gap-3 p-3 bg-gray-800 rounded-lg cursor-pointer hover:bg-gray-750 transition-colors"
            >
              <input
                type="radio"
                name="acceptance"
                value={option.value}
                checked={acceptanceMode === option.value}
                onChange={(e) => onAcceptanceModeChange(e.target.value as 'Auto' | 'Manual')}
                className="w-4 h-4 text-blue-600"
              />
              <div className="flex-1">
                <div className="text-white">{option.label}</div>
                <div className="text-sm text-gray-400">{option.desc}</div>
              </div>
            </label>
          ))}
        </div>
      </div>

      {/* 密码保护设置 */}
      <div>
        <h3 className="text-white font-medium mb-3">密码保护</h3>
        <div className="space-y-3">
          <label className="flex items-center gap-3 p-3 bg-gray-800 rounded-lg">
            <input
              type="checkbox"
              checked={passwordEnabled}
              onChange={handlePasswordToggle}
              className="w-4 h-4 text-blue-600"
            />
            <div className="flex-1">
              <div className="text-white">启用密码保护</div>
              <div className="text-sm text-gray-400">
                被控端连接时需要提供密码
              </div>
            </div>
          </label>

          {showPasswordInput && (
            <div className="p-3 bg-gray-800 rounded-lg space-y-3">
              <input
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="输入密码"
                className="w-full px-3 py-2 bg-gray-700 text-white rounded border border-gray-600 focus:border-blue-500 focus:outline-none"
                autoFocus
              />
              <div className="flex gap-2">
                <button
                  onClick={handlePasswordSubmit}
                  disabled={!password.trim()}
                  className="flex-1 px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:bg-gray-600 disabled:cursor-not-allowed text-white rounded transition-colors"
                >
                  确定
                </button>
                <button
                  onClick={() => {
                    setShowPasswordInput(false);
                    setPassword('');
                  }}
                  className="flex-1 px-4 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded transition-colors"
                >
                  取消
                </button>
              </div>
            </div>
          )}

          {passwordEnabled && !showPasswordInput && (
            <div className="p-3 bg-gray-800 rounded-lg">
              <div className="flex items-center justify-between">
                <span className="text-green-500 text-sm">✓ 密码保护已启用</span>
                <button
                  onClick={() => setShowPasswordInput(true)}
                  className="text-blue-400 hover:text-blue-300 text-sm transition-colors"
                >
                  修改密码
                </button>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
