// 设置面板组件

import React, { useState } from 'react';

interface SettingsPanelProps {
  qualityLevel: 'Smooth' | 'Balanced' | 'Original';
  acceptanceMode: 'Auto' | 'Manual';
  passwordEnabled: boolean;
  onQualityChange: (level: 'Smooth' | 'Balanced' | 'Original') => void;
  onAcceptanceModeChange: (mode: 'Auto' | 'Manual') => void;
  onPasswordChange: (enabled: boolean, password?: string) => void;
}

const SectionTitle: React.FC<{ icon: React.ReactNode; title: string }> = ({ icon, title }) => (
  <div className="flex items-center gap-2 mb-3">
    <div className="w-6 h-6 rounded-lg flex items-center justify-center"
      style={{ background: 'rgba(224,90,122,0.15)' }}>
      <span style={{ color: '#e05a7a' }}>{icon}</span>
    </div>
    <h3 className="text-sm font-semibold text-white">{title}</h3>
  </div>
);

export const SettingsPanel: React.FC<SettingsPanelProps> = ({
  qualityLevel, acceptanceMode, passwordEnabled,
  onQualityChange, onAcceptanceModeChange, onPasswordChange,
}) => {
  const [showPasswordInput, setShowPasswordInput] = useState(false);
  const [password, setPassword] = useState('');

  const handlePasswordToggle = () => {
    if (passwordEnabled) { onPasswordChange(false); setPassword(''); }
    else setShowPasswordInput(true);
  };

  const handlePasswordSubmit = () => {
    if (password.trim()) { onPasswordChange(true, password); setShowPasswordInput(false); setPassword(''); }
  };

  const radioStyle = (active: boolean) => ({
    background: active ? 'rgba(224,90,122,0.12)' : 'rgba(255,255,255,0.03)',
    border: `1px solid ${active ? 'rgba(224,90,122,0.4)' : 'rgba(255,255,255,0.08)'}`,
  });

  return (
    <div className="space-y-6">
      {/* 画质 */}
      <div>
        <SectionTitle icon={<svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 10l4.553-2.069A1 1 0 0121 8.82v6.36a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z" /></svg>} title="画质级别" />
        <div className="space-y-1.5">
          {([
            { value: 'Smooth',   label: '流畅', desc: '低带宽优先' },
            { value: 'Balanced', label: '均衡', desc: '画质与带宽平衡' },
            { value: 'Original', label: '原画', desc: '最高画质' },
          ] as const).map(opt => (
            <label key={opt.value} className="flex items-center gap-3 px-4 py-3 rounded-xl cursor-pointer transition-all duration-200"
              style={radioStyle(qualityLevel === opt.value)}>
              <div className="w-4 h-4 rounded-full border-2 flex items-center justify-center flex-shrink-0 transition-all"
                style={{ borderColor: qualityLevel === opt.value ? '#e05a7a' : '#4b5563' }}>
                {qualityLevel === opt.value && <div className="w-2 h-2 rounded-full" style={{ background: '#e05a7a' }} />}
              </div>
              <input type="radio" name="quality" value={opt.value} checked={qualityLevel === opt.value}
                onChange={() => onQualityChange(opt.value)} className="sr-only" />
              <div>
                <div className="text-sm text-white">{opt.label}</div>
                <div className="text-xs text-gray-500">{opt.desc}</div>
              </div>
            </label>
          ))}
        </div>
      </div>

      {/* 接受模式 */}
      <div>
        <SectionTitle icon={<svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 11V7a4 4 0 118 0m-4 8v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2z" /></svg>} title="连接接受模式" />
        <div className="space-y-1.5">
          {([
            { value: 'Auto',   label: '自动接受', desc: '自动接受所有连接' },
            { value: 'Manual', label: '手动确认', desc: '需要手动确认每个连接' },
          ] as const).map(opt => (
            <label key={opt.value} className="flex items-center gap-3 px-4 py-3 rounded-xl cursor-pointer transition-all duration-200"
              style={radioStyle(acceptanceMode === opt.value)}>
              <div className="w-4 h-4 rounded-full border-2 flex items-center justify-center flex-shrink-0 transition-all"
                style={{ borderColor: acceptanceMode === opt.value ? '#e05a7a' : '#4b5563' }}>
                {acceptanceMode === opt.value && <div className="w-2 h-2 rounded-full" style={{ background: '#e05a7a' }} />}
              </div>
              <input type="radio" name="acceptance" value={opt.value} checked={acceptanceMode === opt.value}
                onChange={() => onAcceptanceModeChange(opt.value)} className="sr-only" />
              <div>
                <div className="text-sm text-white">{opt.label}</div>
                <div className="text-xs text-gray-500">{opt.desc}</div>
              </div>
            </label>
          ))}
        </div>
      </div>

      {/* 密码保护 */}
      <div>
        <SectionTitle icon={<svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z" /></svg>} title="密码保护" />
        <label className="flex items-center gap-3 px-4 py-3 rounded-xl cursor-pointer transition-all duration-200"
          style={radioStyle(passwordEnabled)}>
          <div className="relative w-9 h-5 rounded-full transition-all duration-200 flex-shrink-0"
            style={{ background: passwordEnabled ? '#e05a7a' : 'rgba(255,255,255,0.1)' }}
            onClick={handlePasswordToggle}>
            <div className="absolute top-0.5 w-4 h-4 rounded-full bg-white shadow transition-all duration-200"
              style={{ left: passwordEnabled ? '18px' : '2px' }} />
          </div>
          <div>
            <div className="text-sm text-white">启用密码保护</div>
            <div className="text-xs text-gray-500">连接时需要提供密码</div>
          </div>
        </label>

        {showPasswordInput && (
          <div className="mt-2 p-4 rounded-xl space-y-3"
            style={{ background: 'rgba(255,255,255,0.03)', border: '1px solid rgba(255,255,255,0.08)' }}>
            <input type="password" value={password} onChange={e => setPassword(e.target.value)}
              placeholder="输入密码" autoFocus
              className="w-full px-3 py-2 rounded-lg text-white text-sm placeholder-gray-600 input-glow"
              style={{ background: 'rgba(255,255,255,0.06)', border: '1px solid rgba(255,255,255,0.1)' }} />
            <div className="flex gap-2">
              <button onClick={handlePasswordSubmit} disabled={!password.trim()}
                className="flex-1 py-2 rounded-lg text-sm font-medium transition-all btn-primary disabled:opacity-50 text-white">
                确定
              </button>
              <button onClick={() => { setShowPasswordInput(false); setPassword(''); }}
                className="flex-1 py-2 rounded-lg text-sm font-medium text-gray-400 transition-all"
                style={{ background: 'rgba(255,255,255,0.06)', border: '1px solid rgba(255,255,255,0.08)' }}>
                取消
              </button>
            </div>
          </div>
        )}

        {passwordEnabled && !showPasswordInput && (
          <div className="mt-2 px-4 py-3 rounded-xl flex items-center justify-between"
            style={{ background: 'rgba(16,185,129,0.08)', border: '1px solid rgba(16,185,129,0.2)' }}>
            <span className="text-xs" style={{ color: '#10b981' }}>✓ 密码保护已启用</span>
            <button onClick={() => setShowPasswordInput(true)}
              className="text-xs transition-colors" style={{ color: '#e05a7a' }}>
              修改
            </button>
          </div>
        )}
      </div>
    </div>
  );
};
