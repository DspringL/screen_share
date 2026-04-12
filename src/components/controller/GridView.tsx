// 网格视图组件 - 显示多个被控端的视频流

import React, { useEffect, useRef, useState, useCallback } from 'react';
import { validateFrameData, createVideoChunk, isKeyFrame } from '../../utils/frameDataProcessor';

interface VideoStream {
  agentId: string;
  displayName: string;
  frameData?: Uint8Array;
  isKeyframe?: boolean;
  frameId?: number; // 递增 ID，用于触发解码
}

interface GridViewProps {
  streams: VideoStream[];
  onFullscreen: (agentId: string) => void;
  frameKeyframeMap?: React.MutableRefObject<Map<number, boolean>>;
  agentKeyframeRef?: React.MutableRefObject<Map<string, { data: Uint8Array; frameId: number }>>;
  /** 注册每个 agent 的 canvas 元素，供全屏模式直接复用 */
  canvasRefMap?: React.MutableRefObject<Map<string, HTMLCanvasElement>>;
}

/**
 * 单个视频流画面组件，使用 VideoDecoder (WebCodecs) 解码 H.264
 */
const VideoCell: React.FC<{
  stream: VideoStream;
  onFullscreen: (agentId: string) => void;
  frameKeyframeMap?: React.MutableRefObject<Map<number, boolean>>;
  agentKeyframeRef?: React.MutableRefObject<Map<string, { data: Uint8Array; frameId: number }>>;
  canvasRefMap?: React.MutableRefObject<Map<string, HTMLCanvasElement>>;
}> = ({ stream, onFullscreen, frameKeyframeMap, agentKeyframeRef, canvasRefMap }) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const decoderRef = useRef<VideoDecoder | null>(null);
  const frameCountRef = useRef(0);
  const [hasError, setHasError] = useState(false);
  const [errorMessage, setErrorMessage] = useState('');
  const [isWaitingForKeyframe, setIsWaitingForKeyframe] = useState(true);
  const [supportsWebCodecs, setSupportsWebCodecs] = useState(false);
  const lastKeyframeRef = useRef<Uint8Array | null>(null);
  const isWaitingRef = useRef(true);
  // 缓存解码器就绪前到达的关键帧，就绪后立即处理
  const pendingKeyframeRef = useRef<Uint8Array | null>(null);

  // 检查 WebCodecs 支持
  useEffect(() => {
    const supported = 'VideoDecoder' in window && 'VideoEncoder' in window;
    setSupportsWebCodecs(supported);
    if (!supported) {
      setHasError(true);
      setErrorMessage('浏览器不支持 WebCodecs');
    }
  }, []);

  // canvas 挂载时注册到 canvasRefMap，卸载时移除
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || !canvasRefMap) return;
    const map = canvasRefMap.current;
    map.set(stream.agentId, canvas);
    return () => { map.delete(stream.agentId); };
  }, [stream.agentId, canvasRefMap]);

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
    pendingKeyframeRef.current = null;
    isWaitingRef.current = true;
    setIsWaitingForKeyframe(true);
  }, []);

  // 从 agentKeyframeRef 获取缓存关键帧的稳定函数引用
  const getCachedKeyframe = useCallback(() => {
    return agentKeyframeRef?.current.get(stream.agentId);
  }, [agentKeyframeRef, stream.agentId]);

  // 从 frameKeyframeMap 查询 isKeyframe 的稳定函数引用
  const getIsKeyframe = useCallback((frameId: number) => {
    return frameKeyframeMap?.current.get(frameId);
  }, [frameKeyframeMap]);

  // 初始化 VideoDecoder
  useEffect(() => {
    if (!supportsWebCodecs) return;

    resetDecoder();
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
            // 设置 Canvas 尺寸
            canvas.width = videoFrame.displayWidth;
            canvas.height = videoFrame.displayHeight;
            
            const ctx = canvas.getContext('2d');
            if (ctx) {
              ctx.clearRect(0, 0, canvas.width, canvas.height);
              ctx.drawImage(videoFrame, 0, 0);
            }
            
            frameCountRef.current++;
            
            // 收到第一帧后不再等待关键帧
            if (isWaitingRef.current) {
              isWaitingRef.current = false;
              setIsWaitingForKeyframe(false);
            }
            
            console.debug(`[VideoCell] Frame ${frameCountRef.current} rendered for ${stream.agentId}: ${videoFrame.displayWidth}x${videoFrame.displayHeight}`);
          } catch (e) {
            console.error('[VideoCell] Error rendering frame:', e);
            setHasError(true);
            setErrorMessage('渲染失败');
          } finally {
            videoFrame.close();
          }
        },
        error: (e) => {
          console.error(`[VideoCell] Decoder error for ${stream.agentId}:`, e);
          setHasError(true);
          setErrorMessage(`解码器错误: ${e.message}`);
          decoderRef.current = null;
        },
      });

      decoder.configure({
        codec: 'avc1.42C01F',  // Baseline Profile, Level 3.1 (匹配 openh264 输出)
        optimizeForLatency: true,
        hardwareAcceleration: 'prefer-hardware'
      });
      
      console.info(`[VideoCell] ✅ Decoder configured for agent: ${stream.agentId}, state: ${decoder.state}`);
      decoderRef.current = decoder;

      // 解码器就绪后，立即处理缓存的关键帧
      // 优先用 agentKeyframeRef（最新关键帧），其次用 pendingKeyframeRef
      const cachedKf = getCachedKeyframe();
      const kfData = cachedKf?.data ?? pendingKeyframeRef.current;
      if (kfData) {
        pendingKeyframeRef.current = null;
        console.info(`[VideoCell] 🔄 Processing cached keyframe after decoder ready, size: ${kfData.length}B`);
        try {
          const chunk = createVideoChunk(kfData, true);
          if (chunk) {
            lastKeyframeRef.current = kfData;
            isWaitingRef.current = false;
            setIsWaitingForKeyframe(false);
            decoder.decode(chunk);
          }
        } catch (e) {
          console.error('[VideoCell] Failed to decode cached keyframe:', e);
        }
      }

    } catch (e) {
      console.error('[VideoCell] Failed to initialize decoder:', e);
      setHasError(true);
      setErrorMessage(`初始化失败: ${e instanceof Error ? e.message : '未知错误'}`);
    }

    return () => {
      resetDecoder();
    };
  }, [stream.agentId, supportsWebCodecs, resetDecoder, getCachedKeyframe]);

  // 收到新帧时解码 - 依赖 frameId 确保每帧都触发，不依赖 frameData 引用
  // frameKeyframeMap 和 stream.frameData 通过 ref/closure 访问，不需要加入依赖
  useEffect(() => {    // frameId 为 undefined 说明是 refreshConnections 触发的重复渲染，跳过
    if (stream.frameId === undefined) return;
    if (!stream.frameData || stream.frameData.length === 0 || !supportsWebCodecs) {
      return;
    }
    
    const decoder = decoderRef.current;
    if (!decoder || decoder.state === 'closed') {
      // 关键帧到达但解码器还未就绪，缓存它，等解码器就绪后处理
      const isKf = (stream.frameId !== undefined && getIsKeyframe(stream.frameId)) 
        || isKeyFrame(stream.frameData);
      if (isKf && stream.frameData) {
        console.info(`[VideoCell] 📦 Caching keyframe for ${stream.agentId} (decoder not ready)`);
        pendingKeyframeRef.current = stream.frameData;
      }
      return;
    }
    if (decoder.state !== 'configured') {
      const isKf = (stream.frameId !== undefined && getIsKeyframe(stream.frameId)) 
        || isKeyFrame(stream.frameData);
      if (isKf && stream.frameData) {
        console.info(`[VideoCell] 📦 Caching keyframe for ${stream.agentId} (decoder not configured)`);
        pendingKeyframeRef.current = stream.frameData;
      }
      return;
    }

    try {
      if (!validateFrameData(stream.frameData)) {
        return;
      }

      // 优先从 frameKeyframeMap 查询（后端权威来源），避免 refreshConnections 覆盖问题
      const isKfFromMap = stream.frameId !== undefined 
        ? getIsKeyframe(stream.frameId) 
        : undefined;
      const isKf = isKfFromMap !== undefined ? isKfFromMap : isKeyFrame(stream.frameData);
      
      console.log(`[VideoCell] Processing frame for ${stream.agentId}: isKf=${isKf}, frameId=${stream.frameId}, size=${stream.frameData.length}B`);

      // 关键帧：保存并解除等待状态
      if (isKf) {
        lastKeyframeRef.current = stream.frameData;
        isWaitingRef.current = false;
        setIsWaitingForKeyframe(false);
        console.info(`[VideoCell] 🔑 Keyframe for ${stream.agentId}, size: ${stream.frameData.length}B, frameId: ${stream.frameId}`);
      }
      
      // 还没收到关键帧，先检查 agentKeyframeRef 里是否有缓存的关键帧
      if (!isKf && !lastKeyframeRef.current) {
        const cachedKf = getCachedKeyframe();
        if (cachedKf) {
          console.info(`[VideoCell] 🔄 Using cached keyframe from agentKeyframeRef for ${stream.agentId}, size: ${cachedKf.data.length}B`);
          try {
            const kfChunk = createVideoChunk(cachedKf.data, true);
            if (kfChunk) {
              lastKeyframeRef.current = cachedKf.data;
              isWaitingRef.current = false;
              setIsWaitingForKeyframe(false);
              decoder.decode(kfChunk);
              // 继续处理当前 delta 帧
            }
          } catch (e) {
            console.error('[VideoCell] Failed to decode cached keyframe:', e);
            return;
          }
        } else {
          return; // 真的没有关键帧，跳过
        }
      }
      
      const chunk = createVideoChunk(stream.frameData, isKf);
      if (!chunk) return;
      
      decoder.decode(chunk);
      
    } catch (e) {
      console.error(`[VideoCell] ❌ Decode error for ${stream.agentId}:`, e);
      setHasError(true);
      setErrorMessage(`解码失败: ${e instanceof Error ? e.message : '未知错误'}`);
    }
  // stream.frameData 通过 stream.frameId 触发，不直接加入依赖（避免重复触发）
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [stream.frameId, stream.agentId, supportsWebCodecs, getCachedKeyframe, getIsKeyframe]);

  // 重试函数
  const handleRetry = useCallback(() => {
    resetDecoder();
    setHasError(false);
    setErrorMessage('');
    setIsWaitingForKeyframe(true);
  }, [resetDecoder]);

  return (
    <div
      className="relative bg-gray-900 rounded-xl overflow-hidden cursor-pointer transition-all duration-200"
      style={{ border: '1px solid rgba(255,255,255,0.06)', minHeight: '120px' }}
      onDoubleClick={() => onFullscreen(stream.agentId)}
      onMouseEnter={e => (e.currentTarget.style.borderColor = 'rgba(224,90,122,0.4)')}
      onMouseLeave={e => (e.currentTarget.style.borderColor = 'rgba(255,255,255,0.06)')}
    >
      <canvas ref={canvasRef} className="w-full h-full object-contain bg-gray-950" style={{ minHeight: '120px' }} />

      {/* 等待关键帧 */}
      {isWaitingForKeyframe && !hasError && supportsWebCodecs && (
        <div className="absolute inset-0 flex items-center justify-center">
          <div className="text-center">
            <div className="w-8 h-8 rounded-full border-2 border-t-transparent animate-spin mx-auto mb-2"
              style={{ borderColor: '#e05a7a', borderTopColor: 'transparent' }} />
            <div className="text-xs text-gray-500">同步中...</div>
          </div>
        </div>
      )}

      {/* 无帧占位 */}
      {!stream.frameData && !isWaitingForKeyframe && !hasError && supportsWebCodecs && (
        <div className="absolute inset-0 flex items-center justify-center text-gray-600 text-xs">等待画面...</div>
      )}

      {/* 错误状态 */}
      {hasError && (
        <div className="absolute inset-0 flex items-center justify-center">
          <div className="text-center px-4">
            <div className="text-2xl mb-2">⚠️</div>
            <div className="text-xs text-gray-400 mb-2">{errorMessage}</div>
            <button onClick={handleRetry}
              className="px-3 py-1 rounded-lg text-xs font-medium transition-all"
              style={{ background: 'rgba(224,90,122,0.15)', border: '1px solid rgba(224,90,122,0.3)', color: '#e05a7a' }}>
              重试
            </button>
          </div>
        </div>
      )}

      {/* 标签 */}
      <div className="absolute top-2 left-2 px-2 py-0.5 rounded-lg text-xs text-white"
        style={{ background: 'rgba(0,0,0,0.6)', backdropFilter: 'blur(4px)' }}>
        {stream.displayName} {frameCountRef.current > 0 && <span style={{ color: '#e05a7a' }}>({frameCountRef.current})</span>}
      </div>

      {/* 全屏按钮 */}
      <button onClick={() => onFullscreen(stream.agentId)}
        className="absolute top-2 right-2 w-7 h-7 rounded-lg flex items-center justify-center transition-all opacity-0 hover:opacity-100"
        style={{ background: 'rgba(0,0,0,0.6)', backdropFilter: 'blur(4px)' }}
        title="全屏显示">
        <svg className="w-3.5 h-3.5 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
            d="M4 8V4m0 0h4M4 4l5 5m11-1V4m0 0h-4m4 0l-5 5M4 16v4m0 0h4m-4 0l5-5m11 5l-5-5m5 5v-4m0 4h-4" />
        </svg>
      </button>
    </div>
  );
};

/**
 * 网格视图组件
 * 监控风格：1格独占，2格左右，3-4格2x2，5-6格2x3，7-9格3x3，以此类推
 * 一屏内铺满，超出时滚动
 */
export const GridView: React.FC<GridViewProps> = ({ streams, onFullscreen, frameKeyframeMap, agentKeyframeRef, canvasRefMap }) => {
  // 根据数量计算列数
  const getCols = (count: number) => {
    if (count <= 1) return 1;
    if (count <= 4) return 2;
    if (count <= 9) return 3;
    return 4;
  };

  const cols = getCols(streams.length);
  // 行数：向上取整
  const rows = streams.length === 0 ? 0 : Math.ceil(streams.length / cols);
  // 是否需要滚动：超过一屏的行数阈值（cols决定行高，超过3行时滚动）
  const maxRowsInView = cols <= 1 ? 1 : cols <= 2 ? 2 : 3;
  const needsScroll = rows > maxRowsInView;

  if (streams.length === 0) {
    return (
      <div className="flex items-center justify-center h-full" style={{ background: '#0f0f13' }}>
        <div className="text-center animate-fade-in-up">
          <div className="w-16 h-16 rounded-2xl mx-auto mb-4 flex items-center justify-center"
            style={{ background: 'rgba(224,90,122,0.08)', border: '1px solid rgba(224,90,122,0.15)' }}>
            <svg className="w-8 h-8" style={{ color: '#e05a7a', opacity: 0.6 }} fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5}
                d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />
            </svg>
          </div>
          <p className="text-gray-400 text-sm font-medium mb-1">暂无连接的 Sharer</p>
          <p className="text-gray-600 text-xs">等待 Sharer 连接...</p>
        </div>
      </div>
    );
  }

  return (
    <div className={`h-full ${needsScroll ? 'overflow-y-auto' : 'overflow-hidden'}`}
      style={{ background: '#0f0f13' }}>
      <div
        className="grid gap-1 p-1"
        style={{
          gridTemplateColumns: `repeat(${cols}, 1fr)`,
          // 不超出一屏时等分高度，超出时每行固定比例高度
          gridTemplateRows: needsScroll
            ? `repeat(${rows}, calc((100vh - 60px) / ${maxRowsInView}))`
            : `repeat(${rows}, 1fr)`,
          height: needsScroll ? 'auto' : '100%',
        }}
      >
        {/* 填充空格，保持网格对齐（如3格填第4格空位） */}
        {Array.from({ length: cols * rows }).map((_, i) => {
          const stream = streams[i];
          if (!stream) {
            // 空格占位
            return (
              <div key={`empty-${i}`} className="rounded-xl"
                style={{ background: 'rgba(255,255,255,0.02)', border: '1px solid rgba(255,255,255,0.04)' }} />
            );
          }
          return (
            <VideoCell
              key={stream.agentId}
              stream={stream}
              onFullscreen={onFullscreen}
              frameKeyframeMap={frameKeyframeMap}
              agentKeyframeRef={agentKeyframeRef}
              canvasRefMap={canvasRefMap}
            />
          );
        })}
      </div>
    </div>
  );
};
