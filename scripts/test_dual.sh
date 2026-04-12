#!/bin/bash
# ============================================================
# 双窗口功能测试脚本
# 同时启动主控端和被控端两个 GUI 窗口
# 使用方法：bash scripts/test_dual.sh
# ============================================================

# 日志目录
LOG_DIR="logs/test_$(date +%Y%m%d_%H%M%S)"
mkdir -p "$LOG_DIR"

CONTROLLER_LOG="$LOG_DIR/controller.log"
AGENT_LOG="$LOG_DIR/agent.log"

echo "========================================"
echo "  ScreenShare 双窗口测试"
echo "  日志目录: $LOG_DIR"
echo "========================================"
echo ""
echo "将启动两个窗口："
echo "  [主控端] 标题: ScreenShare          端口: 5173"
echo "  [被控端] 标题: ScreenShare - 被控端  端口: 5174"
echo ""
echo "测试步骤："
echo "  1. 主控端窗口 → 点击【主控端】→ 点击【启动服务器】"
echo "  2. 被控端窗口 → 点击【被控端】→ 输入 127.0.0.1:8888 → 点击【连接】"
echo "  3. 观察主控端网格视图是否出现画面"
echo ""
read -p "按 Enter 开始..."

echo ""
echo "[$(date +%H:%M:%S)] 启动主控端..."
RUST_LOG=screenshare=debug,info npm run tauri:dev:controller > "$CONTROLLER_LOG" 2>&1 &
CTRL_PID=$!
echo "主控端 PID=$CTRL_PID  日志: $CONTROLLER_LOG"

# 等待 Vite 启动
sleep 5

echo "[$(date +%H:%M:%S)] 启动被控端..."
RUST_LOG=screenshare=debug,info npm run tauri:dev:agent > "$AGENT_LOG" 2>&1 &
AGENT_PID=$!
echo "被控端 PID=$AGENT_PID  日志: $AGENT_LOG"

echo ""
echo "两个窗口正在启动，请稍候..."
echo ""
echo "实时查看日志："
echo "  主控端: tail -f $CONTROLLER_LOG"
echo "  被控端: tail -f $AGENT_LOG"
echo ""
echo "按 Enter 查看最新日志，输入 q 退出并停止所有进程"

while true; do
    read -r input
    if [ "$input" = "q" ]; then
        break
    fi
    echo ""
    echo "=== 主控端日志（最新15行）==="
    tail -15 "$CONTROLLER_LOG" 2>/dev/null || echo "（暂无）"
    echo ""
    echo "=== 被控端日志（最新15行）==="
    tail -15 "$AGENT_LOG" 2>/dev/null || echo "（暂无）"
    echo ""
    echo "按 Enter 刷新，输入 q 退出..."
done

echo ""
echo "停止所有进程..."
kill $CTRL_PID $AGENT_PID 2>/dev/null
# 同时杀掉子进程（Vite + Rust binary）
pkill -f "screenshare" 2>/dev/null || true
pkill -f "vite" 2>/dev/null || true

echo "日志已保存到: $LOG_DIR"
