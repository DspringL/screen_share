// 主控端类型定义

/**
 * 视频流信息
 */
export interface VideoStream {
  agentId: string;
  displayName: string;
  frameData?: Uint8Array;
}

/**
 * 连接信息
 */
export interface Connection {
  agentId: string;
  address: string;
  displayName: string;
  status: 'Connected' | 'PendingAuth' | 'Disconnecting';
  connectedAt: string;
}

/**
 * 主控端设置
 */
export interface ControllerSettings {
  qualityLevel: 'Smooth' | 'Balanced' | 'Original';
  acceptanceMode: 'Auto' | 'Manual';
  passwordEnabled: boolean;
  password?: string;
}

/**
 * 网格布局信息
 */
export interface GridLayout {
  cols: number;
  rows: number;
  cellWidth: number;
  cellHeight: number;
}

/**
 * 帧数据
 */
export interface FrameData {
  agentId: string;
  sequence: number;
  timestamp: number;
  data: Uint8Array;
}
