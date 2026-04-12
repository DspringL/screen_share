// 帧数据处理器单元测试

import { decodeFrameData, validateFrameData, isKeyFrame, createVideoChunk } from '../frameDataProcessor';

describe('frameDataProcessor', () => {
  describe('decodeFrameData', () => {
    it('should decode valid base64 data', () => {
      const testData = 'AAAAAQZ0ZXN0'; // base64 for [0,0,0,1,102,116,101,115,116]
      const result = decodeFrameData(testData);
      expect(result).toBeInstanceOf(Uint8Array);
      expect(result.length).toBeGreaterThan(0);
    });

    it('should throw error for invalid base64', () => {
      expect(() => decodeFrameData('invalid-base64!')).toThrow();
    });

    it('should handle empty string', () => {
      const result = decodeFrameData('');
      expect(result).toBeInstanceOf(Uint8Array);
      expect(result.length).toBe(0);
    });
  });

  describe('validateFrameData', () => {
    it('should validate H.264 NAL unit start code', () => {
      const validFrame = new Uint8Array([0x00, 0x00, 0x00, 0x01, 0x67, 0x42]); // SPS NAL unit
      expect(validateFrameData(validFrame)).toBe(true);
    });

    it('should reject invalid start code', () => {
      const invalidFrame = new Uint8Array([0x00, 0x00, 0x01, 0x67, 0x42]);
      expect(validateFrameData(invalidFrame)).toBe(false);
    });

    it('should reject empty data', () => {
      expect(validateFrameData(new Uint8Array())).toBe(false);
      expect(validateFrameData(null as unknown as Uint8Array)).toBe(false);
    });

    it('should reject too short data', () => {
      const shortFrame = new Uint8Array([0x00, 0x00]);
      expect(validateFrameData(shortFrame)).toBe(false);
    });
  });

  describe('isKeyFrame', () => {
    it('should detect IDR frame (type 5)', () => {
      const idrFrame = new Uint8Array([0x00, 0x00, 0x00, 0x01, 0x65]); // IDR NAL unit
      expect(isKeyFrame(idrFrame)).toBe(true);
    });

    it('should detect SPS frame (type 7)', () => {
      const spsFrame = new Uint8Array([0x00, 0x00, 0x00, 0x01, 0x67]); // SPS NAL unit
      expect(isKeyFrame(spsFrame)).toBe(true);
    });

    it('should detect PPS frame (type 8)', () => {
      const ppsFrame = new Uint8Array([0x00, 0x00, 0x00, 0x01, 0x68]); // PPS NAL unit
      expect(isKeyFrame(ppsFrame)).toBe(true);
    });

    it('should reject P frame (type 1)', () => {
      const pFrame = new Uint8Array([0x00, 0x00, 0x00, 0x01, 0x41]); // P frame NAL unit
      expect(isKeyFrame(pFrame)).toBe(false);
    });

    it('should reject invalid frame data', () => {
      const invalidFrame = new Uint8Array([0x01, 0x02, 0x03]);
      expect(isKeyFrame(invalidFrame)).toBe(false);
    });
  });

  describe('createVideoChunk', () => {
    // Mock EncodedVideoChunk for testing
    beforeAll(() => {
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

    it('should create keyframe chunk', () => {
      const validFrame = new Uint8Array([0x00, 0x00, 0x00, 0x01, 0x67, 0x42]);
      const chunk = createVideoChunk(validFrame, true);
      expect(chunk).not.toBeNull();
      expect((chunk as unknown as { type: string }).type).toBe('key');
    });

    it('should create delta frame chunk', () => {
      const validFrame = new Uint8Array([0x00, 0x00, 0x00, 0x01, 0x41, 0x42]);
      const chunk = createVideoChunk(validFrame, false);
      expect(chunk).not.toBeNull();
      expect((chunk as unknown as { type: string }).type).toBe('delta');
    });

    it('should return null for invalid frame data', () => {
      const invalidFrame = new Uint8Array([0x01, 0x02, 0x03]);
      const chunk = createVideoChunk(invalidFrame, true);
      expect(chunk).toBeNull();
    });
  });
});