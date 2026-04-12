// 全屏视图组件
// 直接复用 GridView 中已渲染的 canvas，实现丝滑无黑屏切换
// 退出按钮：仅在鼠标移到右上角区域时显示，ESC 也可退出

import React, { useEffect, useRef, useState, useCallback } from 'react';

interface FullscreenViewProps {
  agentId: string;
  displayName: string;
  frameData?: Uint8Array;
  isKeyframe?: boolean;
  frameId?: number;
  /** GridView 中对应 agent 的 canvas 元素，直接复用其内容 */
  sourceCanvas?: HTMLCanvasElement;
  onExit: () => void;
}

export const FullscreenView: React.FC<FullscreenViewProps> = ({
  agentId, displayName, frameData, isKeyframe, frameId, sourceCanvas, onExit,
}) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const decoderRef = useRef<VideoDecoder | null>(null);
  const lastKeyframeRef = useRef<Uint8Array | null>(null);
  const [supportsWebCodecs] = useState(() => 'VideoDecoder' in window);
  const [showExitBtn, setShowExitBtn] = useState(false);
  const onBtnRef = useRef(false);
  // 动画帧 ID，用于持续从 sourceCanvas 复制画面
  const rafRef = useRef<number>(0);

  // 从 sourceCanvas 持续复制画面到全屏 canvas（丝滑无黑屏）
  useEffect(() => {
    if (!sourceCanvas) return;
    const canvas = canvasRef.current;
    if (!canvas) return;

    const copyFrame = () => {
      if (sourceCanvas.width > 0 && sourceCanvas.height > 0) {
        canvas.width = sourceCanvas.width;
        canvas.height = sourceCanvas.height;
        const ctx = canvas.getContext('2d');
        if (ctx) ctx.drawImage(sourceCanvas, 0, 0);
      }
      rafRef.current = requestAnimationFrame(copyFrame);
    };

    rafRef.current = requestAnimationFrame(copyFrame);
    return () => cancelAnimationFrame(rafRef.current);
  }, [sourceCanvas]);

  // 没有 sourceCanvas 时，自己解码（降级方案）
  useEffect(() => {
    if (sourceCanvas || !supportsWebCodecs) return;

    const decoder = new VideoDecoder({
      output: (videoFrame) => {
        const canvas = canvasRef.current;
        if (!canvas) { videoFrame.close(); return; }
        canvas.width = videoFrame.displayWidth;
        canvas.height = videoFrame.displayHeight;
        const ctx = canvas.getContext('2d');
        if (ctx) { ctx.clearRect(0, 0, canvas.width, canvas.height); ctx.drawImage(videoFrame, 0, 0); }
        videoFrame.close();
      },
      error: (e) => console.error('[Fullscreen] Decoder error:', e),
    });
    decoder.configure({ codec: 'avc1.42C01F', optimizeForLatency: true, hardwareAcceleration: 'prefer-hardware' });
    decoderRef.current = decoder;

    // 用 agentKeyframeRef 里的缓存关键帧立即初始化
    return () => { try { decoder.close(); } catch { /* ignore */ } decoderRef.current = null; };
  }, [agentId, supportsWebCodecs, sourceCanvas]);

  // 降级解码新帧
  useEffect(() => {
    if (sourceCanvas || frameId === undefined || !frameData || frameData.length === 0) return;
    const decoder = decoderRef.current;
    if (!decoder || decoder.state !== 'configured') return;
    try {
      if (isKeyframe) lastKeyframeRef.current = frameData;
      if (!isKeyframe && !lastKeyframeRef.current) return;
      decoder.decode(new EncodedVideoChunk({ type: isKeyframe ? 'key' : 'delta', timestamp: Date.now() * 1000, data: frameData }));
    } catch { /* ignore */ }
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [frameId, sourceCanvas]);

  // 鼠标位置：右上角区域（距右 < 150px，距上 < 80px）时显示退出按钮
  const handleMouseMove = useCallback((e: React.MouseEvent) => {
    if (onBtnRef.current) return;
    const fromRight = window.innerWidth - e.clientX;
    const fromTop = e.clientY;
    setShowExitBtn(fromRight < 150 && fromTop < 80);
  }, []);

  return (
    <div
      className="fixed inset-0 bg-black z-[9999]"
      onMouseMove={handleMouseMove}
      style={{ cursor: 'none' }}
    >
      {/* 全屏 Canvas，铺满整个屏幕 */}
      <canvas
        ref={canvasRef}
        style={{ width: '100%', height: '100%', objectFit: 'contain', display: 'block' }}
      />

      {/* 右上角退出按钮 */}
      <div
        className="absolute top-0 right-0 p-3"
        style={{ cursor: 'default' }}
        onMouseEnter={() => { onBtnRef.current = true; setShowExitBtn(true); }}
        onMouseLeave={() => { onBtnRef.current = false; setShowExitBtn(false); }}
      >
        <button
          onClick={onExit}
          className={`
            flex items-center gap-1.5 px-3 py-2 rounded-lg text-sm font-medium
            bg-black bg-opacity-70 text-white border border-white border-opacity-20
            hover:bg-opacity-90 transition-all duration-200
            ${showExitBtn ? 'opacity-100 translate-y-0' : 'opacity-0 -translate-y-2 pointer-events-none'}
          `}
          title="退出全屏（ESC）"
        >
          <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
              d="M9 9V4.5M9 9H4.5M9 9L3.75 3.75M9 15v4.5M9 15H4.5M9 15l-5.25 5.25M15 9h4.5M15 9V4.5M15 9l5.25-5.25M15 15h4.5M15 15v4.5m0-4.5l5.25 5.25" />
          </svg>
          退出全屏
        </button>
      </div>

      {/* 被控端名称（随退出按钮一起显示） */}
      <div className={`absolute top-3 left-3 px-2 py-1 rounded text-xs text-white bg-black bg-opacity-50
        transition-opacity duration-200 ${showExitBtn ? 'opacity-100' : 'opacity-0'}`}
      >
        {displayName}
      </div>
    </div>
  );
};
