// 被控端相关类型定义

/**
 * 连接状态枚举
 */
export enum ConnectionStatus {
  Disconnected = 'disconnected',
  Connecting = 'connecting',
  Connected = 'connected',
  Disconnecting = 'disconnecting',
}

/**
 * 会话历史记录
 */
export interface SessionRecord {
  address: string;
  lastConnected: string; // ISO 8601 格式
}

/**
 * 连接信息
 */
export interface ConnectionInfo {
  status: ConnectionStatus;
  address?: string;
  connectedAt?: string; // ISO 8601 格式
  error?: string;
}
