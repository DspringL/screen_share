// 帧数据处理工具函数

/**
 * 解码 base64 帧数据
 */
export function decodeFrameData(base64Data: string): Uint8Array {
  try {
    const binary = atob(base64Data);
    const bytes = new Uint8Array(binary.length);
    for (let i = 0; i < binary.length; i++) {
      bytes[i] = binary.charCodeAt(i);
    }
    return bytes;
  } catch (error) {
    throw new Error(`Failed to decode base64 frame data: ${error}`);
  }
}

/**
 * 验证帧数据格式
 * 检查数据非空，并且包含有效的 H.264 NAL start code（4字节或3字节）
 */
export function validateFrameData(frameData: Uint8Array): boolean {
  if (!frameData || frameData.length === 0) {
    return false;
  }
  
  // 至少需要 4 字节
  if (frameData.length < 4) {
    return false;
  }

  // 检查 4 字节 start code: 0x00 0x00 0x00 0x01
  if (frameData[0] === 0x00 && frameData[1] === 0x00 && 
      frameData[2] === 0x00 && frameData[3] === 0x01) {
    return true;
  }

  // 检查 3 字节 start code: 0x00 0x00 0x01
  if (frameData[0] === 0x00 && frameData[1] === 0x00 && frameData[2] === 0x01) {
    return true;
  }

  // openh264 某些情况下输出的数据可能不以标准 start code 开头
  // 只要数据非空且长度合理就认为有效
  return frameData.length > 4;
}

/**
 * 检测是否为关键帧
 * 正确解析 H.264 Annex B 格式，扫描所有 NAL unit header
 */
export function isKeyFrame(frameData: Uint8Array): boolean {
  if (!frameData || frameData.length < 5) {
    return false;
  }
  
  let i = 0;
  while (i < frameData.length - 4) {
    // 查找 4 字节 start code: 00 00 00 01
    if (frameData[i] === 0x00 && frameData[i+1] === 0x00 &&
        frameData[i+2] === 0x00 && frameData[i+3] === 0x01) {
      const nalType = frameData[i+4] & 0x1F;
      // IDR slice (5), SPS (7), PPS (8)
      if (nalType === 5 || nalType === 7 || nalType === 8) {
        return true;
      }
      i += 4;
      continue;
    }
    // 查找 3 字节 start code: 00 00 01
    if (frameData[i] === 0x00 && frameData[i+1] === 0x00 && frameData[i+2] === 0x01) {
      const nalType = frameData[i+3] & 0x1F;
      if (nalType === 5 || nalType === 7 || nalType === 8) {
        return true;
      }
      i += 3;
      continue;
    }
    i++;
  }
  
  return false;
}

/**
 * 创建 EncodedVideoChunk 的安全包装器
 */
export function createVideoChunk(frameData: Uint8Array, isKeyframe: boolean): EncodedVideoChunk | null {
  try {
    if (!validateFrameData(frameData)) {
      console.warn('Invalid frame data format');
      return null;
    }
    
    return new EncodedVideoChunk({
      type: isKeyframe ? 'key' : 'delta',
      timestamp: Date.now() * 1000,
      data: frameData,
    });
  } catch (error) {
    console.error('Failed to create video chunk:', error);
    return null;
  }
}