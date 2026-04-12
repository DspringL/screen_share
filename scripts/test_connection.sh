#!/bin/bash
# 集成测试脚本：验证主控端服务器和被控端 CLI 的连通性
# 用法：bash scripts/test_connection.sh

set -e

CLI="./src-tauri/target/debug/screenshare-agent-cli"
PORT=18888  # 使用非默认端口避免冲突
LOG_DIR="/tmp/screenshare_test"

mkdir -p "$LOG_DIR"

echo "=== ScreenShare 连接测试 ==="
echo "端口: $PORT"
echo "日志目录: $LOG_DIR"
echo ""

# 检查 CLI 是否存在
if [ ! -f "$CLI" ]; then
    echo "[ERROR] CLI 工具不存在，请先编译："
    echo "  cargo build --manifest-path src-tauri/Cargo.toml --bin screenshare-agent-cli"
    exit 1
fi

# 清理旧进程
pkill -f "screenshare-agent-cli" 2>/dev/null || true

echo "[1/3] 启动被控端 CLI（连接到 127.0.0.1:$PORT）..."
RUST_LOG=info "$CLI" --address "127.0.0.1:$PORT" > "$LOG_DIR/agent.log" 2>&1 &
AGENT_PID=$!
echo "      被控端 PID: $AGENT_PID"

# 等待连接尝试
sleep 3

# 检查日志
echo ""
echo "[2/3] 被控端日志："
cat "$LOG_DIR/agent.log" | head -20

# 检查是否连接成功
if grep -q "连接成功" "$LOG_DIR/agent.log" 2>/dev/null; then
    echo ""
    echo "[✓] 连接成功！"
elif grep -q "Connection refused\|连接失败\|Failed to connect" "$LOG_DIR/agent.log" 2>/dev/null; then
    echo ""
    echo "[✗] 连接失败（主控端服务器未运行，这是预期的）"
    echo "    请先在 GUI 中启动主控端服务器，再运行此脚本"
fi

echo ""
echo "[3/3] 清理..."
kill $AGENT_PID 2>/dev/null || true

echo ""
echo "=== 测试完成 ==="
echo "完整日志: $LOG_DIR/agent.log"
