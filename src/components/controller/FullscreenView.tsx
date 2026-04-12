// 全屏视图组件

import React, { useEffect, useRef, useState, useCallback } from 'react';

interface FullscreenViewProps {
  agentId: string;
  displayName: string;
  frameData?: Uint8Array;
  isKeyframe?: boolean;
  onExit: () => void;
}

export const FullscreenView: React.FC<FullscreenViewProps> = ({
  agentId, displayName, frameData, isKeyframe, onExit,
}) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const decoderRef = useRef<VideoDecoder | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [hasError, setHasError] = useState(false);
  const [errorMessage, setErrorMessage] = useState('');
  const [supportsWebCodecs, setSupportsWebCodecs] = useState(false);
  const frameCountRef = useRef(0);
  const lastKeyframeRef = useRef<Uint8Array | null>(null);

  // 检查 WebCodecs 支持
  useEffect(() => {
    const supported = 'VideoDecoder' in window && 'VideoEncoder' in window;
    setSupportsWebCodecs(supported);
    
    if (!supported) {
      setHasError(true);
      setErrorMessage('浏览器不支持 WebCodecs API，请使用 Chrome 94+ 或 Edge 94+');
      setIsLoading(false);
    }
  }, []);

  // 重置解码器
  const resetDecoder = useCallback(() => {
    if (decoderRef.current) {
      try {
        decoderRef.current.close();
      } catch (e) {
        console.warn('Error closing decoder:', e);
      }
      decoderRef.current = null;
    }
    frameCountRef.current = 0;
    lastKeyframeRef.current = null;
  }, []);

  // 初始化解码器
  const initializeDecoder = useCallback(() => {
    if (!supportsWebCodecs) return;
    
    resetDecoder();
    setIsLoading(true);
    setHasError(false);
    setErrorMessage('');
    
    try {
      const decoder = new VideoDecoder({
        output: (videoFrame) => {
          const canvas = canvasRef.current;
          if (!canvas) {
            videoFrame.close();
            return;
          }
          
          try {
            // 设置 Canvas 尺寸并保持宽高比
            const containerWidth = canvas.parentElement?.clientWidth || window.innerWidth;
            const containerHeight = canvas.parentElement?.clientHeight || window.innerHeight;
            const aspectRatio = videoFrame.displayWidth / videoFrame.displayHeight;
            
            let canvasWidth = containerWidth;
            let canvasHeight = containerWidth / aspectRatio;
            
            if (canvasHeight > containerHeight) {
              canvasHeight = containerHeight;
              canvasWidth = containerHeight * aspectRatio;
            }
            
            canvas.width = videoFrame.displayWidth;
            canvas.height = videoFrame.displayHeight;
            canvas.style.width = `${canvasWidth}px`;
            canvas.style.height = `${canvasHeight}px`;
            
            const ctx = canvas.getContext('2d');
            if (ctx) {
              ctx.clearRect(0, 0, canvas.width, canvas.height);
              ctx.drawImage(videoFrame, 0, 0);
            }
            
            frameCountRef.current++;
            setIsLoading(false);
            setHasError(false);
            
            console.log(`[FullscreenDecoder] Frame ${frameCountRef.current} rendered: ${videoFrame.displayWidth}x${videoFrame.displayHeight}`);
          } catch (e) {
            console.error('[FullscreenDecoder] Error rendering frame:', e);
            setHasError(true);
            setErrorMessage('帧渲染失败');
          } finally {
            videoFrame.close();
          }
        },
        error: (e) => { 
          console.error('[FullscreenDecoder] Decoder error:', e);
          setHasError(true);
          setErrorMessage(`解码器错误: ${e.message}`);
          setIsLoading(false);
          decoderRef.current = null;
        },
      });
      
      // 配置解码器
      decoder.configure({ 
        codec: 'avc1.42C01F',  // Baseline Profile, Level 3.1
        optimizeForLatency: true,
        hardwareAcceleration: 'prefer-hardware'
      });
      
      decoderRef.current = decoder;
      console.log('[FullscreenDecoder] Decoder initialized for agent:', agentId);
      
    } catch (e) {
      console.error('[FullscreenDecoder] Failed to initialize decoder:', e);
      setHasError(true);
      setErrorMessage(`初始化失败: ${e instanceof Error ? e.message : '未知错误'}`);
      setIsLoading(false);
    }
  }, [agentId, supportsWebCodecs, resetDecoder]);

  // 当 agentId 变化时重新初始化解码器
  useEffect(() => {
    if (supportsWebCodecs) {
      initializeDecoder();
    }
    
    return () => {
      resetDecoder();
    };
  }, [agentId, supportsWebCodecs, initializeDecoder, resetDecoder]);

  // 处理帧数据
  useEffect(() => {
    if (!frameData || frameData.length === 0 || !supportsWebCodecs) return;
    
    const decoder = decoderRef.current;
    if (!decoder || decoder.state === 'closed') {
      console.warn('[FullscreenDecoder] Decoder not ready, reinitializing...');
      initializeDecoder();
      return;
    }

    try {
      // 如果是关键帧，保存它
      if (isKeyframe) {
        lastKeyframeRef.current = frameData;
        console.log('[FullscreenDecoder] Processing keyframe, size:', frameData.length);
      }
      
      // 如果还没有收到关键帧，跳过 delta 帧
      if (!isKeyframe && !lastKeyframeRef.current) {
        console.log('[FullscreenDecoder] Skipping delta frame, waiting for keyframe');
        return;
      }
      
      const chunk = new EncodedVideoChunk({
        type: isKeyframe ? 'key' : 'delta',
        timestamp: Date.now() * 1000,
        data: frameData,
      });
      
      decoder.decode(chunk);
      
    } catch (e) { 
      console.error('[FullscreenDecoder] Decode error:', e);
      setHasError(true);
      setErrorMessage(`解码失败: ${e instanceof Error ? e.message : '未知错误'}`);
      
      // 尝试重新初始化解码器
      setTimeout(() => {
        initializeDecoder();
      }, 1000);
    }
  }, [frameData, isKeyframe, supportsWebCodecs, initializeDecoder]);

  // 重试函数
  const handleRetry = useCallback(() => {
    initializeDecoder();
  }, [initializeDecoder]);

  return (
    <div className="fixed inset-0 bg-black z-[9999] flex flex-col" style={{ zIndex: 9999 }}>
      <div className="absolute top-0 left-0 right-0 bg-gradient-to-b from-black to-transparent p-4 z-10 flex items-center justify-between">
        <div className="bg-black bg-opacity-60 px-4 py-2 rounded text-white text-lg">{displayName}</div>
        <button onClick={onExit} className="bg-black bg-opacity-60 hover:bg-opacity-80 p-3 rounded text-white" title="退出全屏">
          <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
          </svg>
        </button>
      </div>
      
      <div className="flex-1 flex items-center justify-center relative">
        {/* 加载状态 */}
        {isLoading && !hasError && (
          <div className="absolute inset-0 flex items-center justify-center">
            <div className="text-center text-white">
              <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-white mx-auto mb-4"></div>
              <div className="text-lg">正在加载画面...</div>
              <div className="text-sm text-gray-400 mt-2">等待视频流数据</div>
            </div>
          </div>
        )}
        
        {/* 错误状态 */}
        {hasError && (
          <div className="absolute inset-0 flex items-center justify-center">
            <div className="text-center text-white max-w-md">
              <div className="text-6xl mb-4">⚠️</div>
              <div className="text-lg mb-2">画面加载失败</div>
              <div className="text-sm text-gray-400 mb-4">{errorMessage || '请检查网络连接或重新连接'}</div>
              <button 
                onClick={handleRetry}
                className="px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded text-white transition-colors"
              >
                重试
              </button>
            </div>
          </div>
        )}
        
        {/* Canvas 画面 */}
        <canvas 
          ref={canvasRef} 
          className="max-w-full max-h-full object-contain"
          style={{ 
            display: isLoading || hasError ? 'none' : 'block',
            minWidth: '320px',
            minHeight: '240px'
          }}
        />
      </div>
      
      <div className="absolute bottom-4 left-1/2 -translate-x-1/2 bg-black bg-opacity-60 px-4 py-2 rounded text-white text-sm">
        按 ESC 键退出全屏 | 帧数: {frameCountRef.current}
      </div>
    </div>
  );
};
