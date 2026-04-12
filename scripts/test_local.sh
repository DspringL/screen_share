#!/bin/bash
# ============================================================
# 本地功能测试脚本
# 用途：在同一台 macOS 上同时测试主控端（GUI）和被控端（CLI）
# 使用方法：bash scripts/test_local.sh
# ============================================================

set -e

# 颜色输出
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# 日志目录
LOG_DIR="logs/test_$(date +%Y%m%d_%H%M%S)"
mkdir -p "$LOG_DIR"

CONTROLLER_LOG="$LOG_DIR/controller.log"
AGENT_LOG="$LOG_DIR/agent.log"
TEST_LOG="$LOG_DIR/test_summary.log"

echo -e "${BLUE}========================================${NC}"
echo -e "${BLUE}  ScreenShare 本地功能测试${NC}"
echo -e "${BLUE}  日志目录: $LOG_DIR${NC}"
echo -e "${BLUE}========================================${NC}"
echo ""

# 记录测试开始
echo "测试开始时间: $(date)" | tee "$TEST_LOG"
echo "系统信息: $(uname -a)" | tee -a "$TEST_LOG"
echo "" | tee -a "$TEST_LOG"

# 检查构建产物
CLI_BIN="src-tauri/target/debug/screenshare-agent-cli"
if [ ! -f "$CLI_BIN" ]; then
    echo -e "${RED}错误: CLI 工具未构建，请先运行: cargo build --bin screenshare-agent-cli${NC}"
    exit 1
fi

echo -e "${GREEN}✓ CLI 工具已就绪: $CLI_BIN${NC}"

# 检查端口是否被占用
PORT=8888
if lsof -Pi :$PORT -sTCP:LISTEN -t >/dev/null 2>&1; then
    echo -e "${YELLOW}警告: 端口 $PORT 已被占用，尝试终止...${NC}"
    lsof -ti:$PORT | xargs kill -9 2>/dev/null || true
    sleep 1
fi

echo ""
echo -e "${YELLOW}========== 测试步骤 ==========${NC}"
echo ""
echo -e "${BLUE}步骤 1: 启动主控端 GUI${NC}"
echo "  → 将在新终端窗口中启动 Tauri 应用"
echo "  → 日志输出到: $CONTROLLER_LOG"
echo "  → 请在 GUI 中选择【主控端】并点击【启动服务器】"
echo ""
echo -e "${BLUE}步骤 2: 启动被控端 CLI${NC}"
echo "  → 将在后台启动 CLI 被控端"
echo "  → 日志输出到: $AGENT_LOG"
echo "  → 自动连接到 127.0.0.1:8888"
echo ""

# 询问是否继续
read -p "按 Enter 开始测试，Ctrl+C 取消..."

echo ""
echo -e "${GREEN}[$(date +%H:%M:%S)] 启动主控端 GUI...${NC}"

# 启动主控端（在新终端窗口）
RUST_LOG=screenshare=debug,info npm run tauri:dev > "$CONTROLLER_LOG" 2>&1 &
CONTROLLER_PID=$!
echo "主控端 PID: $CONTROLLER_PID" | tee -a "$TEST_LOG"
echo "主控端日志: $CONTROLLER_LOG" | tee -a "$TEST_LOG"

echo -e "${YELLOW}等待主控端启动（15秒）...${NC}"
echo "请在弹出的窗口中：选择【主控端】→ 点击【启动服务器】"
sleep 15

# 检查主控端是否正常运行
if ! kill -0 $CONTROLLER_PID 2>/dev/null; then
    echo -e "${RED}错误: 主控端启动失败，查看日志: $CONTROLLER_LOG${NC}"
    cat "$CONTROLLER_LOG" | tail -20
    exit 1
fi

echo -e "${GREEN}[$(date +%H:%M:%S)] 主控端运行中 (PID: $CONTROLLER_PID)${NC}"
echo ""

# 等待用户确认主控端已启动服务器
read -p "确认已在 GUI 中点击【启动服务器】后，按 Enter 继续..."

echo ""
echo -e "${GREEN}[$(date +%H:%M:%S)] 启动被控端 CLI...${NC}"

# 启动被控端 CLI（详细日志模式）
RUST_LOG=screenshare=debug,info "$CLI_BIN" \
    --address 127.0.0.1:8888 \
    --verbose \
    > "$AGENT_LOG" 2>&1 &
AGENT_PID=$!
echo "被控端 PID: $AGENT_PID" | tee -a "$TEST_LOG"
echo "被控端日志: $AGENT_LOG" | tee -a "$TEST_LOG"

echo -e "${YELLOW}等待被控端连接（10秒）...${NC}"
sleep 10

# 检查被控端状态
if ! kill -0 $AGENT_PID 2>/dev/null; then
    echo -e "${RED}被控端已退出，查看日志:${NC}"
    cat "$AGENT_LOG"
    echo "" | tee -a "$TEST_LOG"
    echo "被控端退出（可能连接失败）" | tee -a "$TEST_LOG"
else
    echo -e "${GREEN}[$(date +%H:%M:%S)] 被控端运行中 (PID: $AGENT_PID)${NC}"
fi

echo ""
echo -e "${YELLOW}========== 实时日志监控 ==========${NC}"
echo "主控端日志 (tail -f $CONTROLLER_LOG)"
echo "被控端日志 (tail -f $AGENT_LOG)"
echo ""
echo -e "${BLUE}被控端最新日志:${NC}"
tail -20 "$AGENT_LOG" 2>/dev/null || echo "（暂无日志）"

echo ""
echo -e "${YELLOW}========== 测试进行中 ==========${NC}"
echo "请在 GUI 中观察："
echo "  1. 主控端连接列表是否出现被控端"
echo "  2. 网格视图是否显示屏幕画面"
echo "  3. 尝试切换画质（设置面板）"
echo "  4. 尝试断开连接"
echo ""
echo "按 Enter 查看最新日志，输入 q 结束测试..."

while true; do
    read -r input
    if [ "$input" = "q" ]; then
        break
    fi
    echo ""
    echo -e "${BLUE}=== 主控端日志（最新20行）===${NC}"
    tail -20 "$CONTROLLER_LOG" 2>/dev/null
    echo ""
    echo -e "${BLUE}=== 被控端日志（最新20行）===${NC}"
    tail -20 "$AGENT_LOG" 2>/dev/null
    echo ""
    echo "按 Enter 刷新，输入 q 结束..."
done

echo ""
echo -e "${YELLOW}========== 清理 ==========${NC}"

# 停止被控端
if kill -0 $AGENT_PID 2>/dev/null; then
    echo "停止被控端 (PID: $AGENT_PID)..."
    kill $AGENT_PID 2>/dev/null
fi

# 停止主控端
if kill -0 $CONTROLLER_PID 2>/dev/null; then
    echo "停止主控端 (PID: $CONTROLLER_PID)..."
    kill $CONTROLLER_PID 2>/dev/null
fi

echo ""
echo -e "${GREEN}========== 测试完成 ==========${NC}"
echo "日志文件保存在: $LOG_DIR"
echo "  主控端日志: $CONTROLLER_LOG"
echo "  被控端日志: $AGENT_LOG"
echo "  测试摘要:   $TEST_LOG"
echo ""
echo "测试结束时间: $(date)" | tee -a "$TEST_LOG"
