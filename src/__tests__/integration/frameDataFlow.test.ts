// 帧数据流集成测试

import { decodeFrameData, validateFrameData, createVideoChunk } from '../../utils/frameDataProcessor';

interface MockChunk {
  type: string;
  timestamp: number;
  data: Uint8Array;
}

describe('Frame Data Flow Integration', () => {
  // 模拟真实的 H.264 帧数据
  const mockKeyframeData = new Uint8Array([
    0x00, 0x00, 0x00, 0x01, // NAL start code
    0x67, 0x42, 0x00, 0x1E, // SPS NAL unit (type 7)
    0x8D, 0x8D, 0x40, 0x50,
    0x00, 0x00, 0x00, 0x01, // Another NAL start code
    0x68, 0xCE, 0x3C, 0x80, // PPS NAL unit (type 8)
    0x00, 0x00, 0x00, 0x01, // Another NAL start code
    0x65, 0x88, 0x84, 0x00, // IDR NAL unit (type 5)
  ]);

  const mockDeltaFrameData = new Uint8Array([
    0x00, 0x00, 0x00, 0x01, // NAL start code
    0x41, 0x9A, 0x24, 0x6C, // P frame NAL unit (type 1)
    0x8F, 0x12, 0x34, 0x56,
  ]);

  beforeAll(() => {
    // Mock EncodedVideoChunk
    (global as unknown as Record<string, unknown>).EncodedVideoChunk = class MockEncodedVideoChunk {
      type: string;
      timestamp: number;
      data: Uint8Array;
      
      constructor(init: { type: string; timestamp: number; data: Uint8Array }) {
        this.type = init.type;
        this.timestamp = init.timestamp;
        this.data = init.data;
      }
    };
  });

  describe('Complete Frame Processing Pipeline', () => {
    it('should process keyframe correctly', () => {
      // 1. 模拟后端发送 base64 编码的帧数据
      const base64Data = btoa(String.fromCharCode(...mockKeyframeData));
      
      // 2. 前端解码
      const decodedData = decodeFrameData(base64Data);
      expect(decodedData).toEqual(mockKeyframeData);
      
      // 3. 验证帧数据格式
      expect(validateFrameData(decodedData)).toBe(true);
      
      // 4. 创建视频块
      const chunk = createVideoChunk(decodedData, true);
      expect(chunk).not.toBeNull();
      expect((chunk as unknown as { type: string }).type).toBe('key');
    });

    it('should process delta frame correctly', () => {
      // 1. 模拟后端发送 base64 编码的帧数据
      const base64Data = btoa(String.fromCharCode(...mockDeltaFrameData));
      
      // 2. 前端解码
      const decodedData = decodeFrameData(base64Data);
      expect(decodedData).toEqual(mockDeltaFrameData);
      
      // 3. 验证帧数据格式
      expect(validateFrameData(decodedData)).toBe(true);
      
      // 4. 创建视频块
      const chunk = createVideoChunk(decodedData, false);
      expect(chunk).not.toBeNull();
      expect((chunk as unknown as { type: string }).type).toBe('delta');
    });

    it('should handle corrupted frame data', () => {
      // 模拟损坏的帧数据
      const corruptedData = new Uint8Array([0x01, 0x02, 0x03, 0x04]);
      const base64Data = btoa(String.fromCharCode(...corruptedData));
      
      const decodedData = decodeFrameData(base64Data);
      expect(validateFrameData(decodedData)).toBe(false);
      
      const chunk = createVideoChunk(decodedData, true);
      expect(chunk).toBeNull();
    });

    it('should handle empty frame data', () => {
      const base64Data = btoa('');
      
      const decodedData = decodeFrameData(base64Data);
      expect(decodedData.length).toBe(0);
      expect(validateFrameData(decodedData)).toBe(false);
      
      const chunk = createVideoChunk(decodedData, true);
      expect(chunk).toBeNull();
    });
  });

  describe('Frame Sequence Processing', () => {
    it('should process keyframe followed by delta frames', () => {
      const frames = [
        { data: mockKeyframeData, isKeyframe: true },
        { data: mockDeltaFrameData, isKeyframe: false },
        { data: mockDeltaFrameData, isKeyframe: false },
      ];

      let hasReceivedKeyframe = false;
      const processedFrames: MockChunk[] = [];

      frames.forEach(frame => {
        const base64Data = btoa(String.fromCharCode(...frame.data));
        const decodedData = decodeFrameData(base64Data);
        
        if (!validateFrameData(decodedData)) {
          return; // Skip invalid frames
        }

        if (frame.isKeyframe) {
          hasReceivedKeyframe = true;
        }

        // Only process frames after receiving keyframe
        if (hasReceivedKeyframe) {
          const chunk = createVideoChunk(decodedData, frame.isKeyframe);
          if (chunk) {
            processedFrames.push(chunk as unknown as MockChunk);
          }
        }
      });

      expect(processedFrames).toHaveLength(3);
      expect(processedFrames[0].type).toBe('key');
      expect(processedFrames[1].type).toBe('delta');
      expect(processedFrames[2].type).toBe('delta');
    });

    it('should skip delta frames before keyframe', () => {
      const frames = [
        { data: mockDeltaFrameData, isKeyframe: false },
        { data: mockDeltaFrameData, isKeyframe: false },
        { data: mockKeyframeData, isKeyframe: true },
        { data: mockDeltaFrameData, isKeyframe: false },
      ];

      let hasReceivedKeyframe = false;
      const processedFrames: MockChunk[] = [];

      frames.forEach(frame => {
        const base64Data = btoa(String.fromCharCode(...frame.data));
        const decodedData = decodeFrameData(base64Data);
        
        if (!validateFrameData(decodedData)) {
          return;
        }

        if (frame.isKeyframe) {
          hasReceivedKeyframe = true;
        }

        // Only process frames after receiving keyframe
        if (hasReceivedKeyframe) {
          const chunk = createVideoChunk(decodedData, frame.isKeyframe);
          if (chunk) {
            processedFrames.push(chunk as unknown as MockChunk);
          }
        }
      });

      // Should only process keyframe and the delta frame after it
      expect(processedFrames).toHaveLength(2);
      expect(processedFrames[0].type).toBe('key');
      expect(processedFrames[1].type).toBe('delta');
    });
  });
});