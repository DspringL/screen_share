#!/bin/bash
# ============================================================
# 自动测试脚本
# 启动主控端和被控端，自动连接，监控日志，发现问题自动报告
# 使用方法：bash scripts/auto_test.sh
# ============================================================

set -e

# 颜色
RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'
BLUE='\033[0;34m'; CYAN='\033[0;36m'; NC='\033[0m'

# 日志目录
LOG_DIR="logs/autotest_$(date +%Y%m%d_%H%M%S)"
mkdir -p "$LOG_DIR"
CTRL_LOG="$LOG_DIR/controller.log"
AGENT_LOG="$LOG_DIR/agent.log"
REPORT="$LOG_DIR/report.md"

echo -e "${BLUE}================================================${NC}"
echo -e "${BLUE}  ScreenShare 自动测试${NC}"
echo -e "${BLUE}  日志目录: $LOG_DIR${NC}"
echo -e "${BLUE}================================================${NC}"
echo ""

# 检查构建产物
if [ ! -f "src-tauri/target/debug/screenshare" ]; then
    echo -e "${YELLOW}首次运行，需要编译（约 1-2 分钟）...${NC}"
fi

# 清理旧进程
pkill -f "screenshare" 2>/dev/null || true
pkill -f "vite" 2>/dev/null || true
sleep 1

# 检查端口
for port in 5173 5174 8888; do
    if lsof -Pi :$port -sTCP:LISTEN -t >/dev/null 2>&1; then
        echo -e "${YELLOW}清理端口 $port...${NC}"
        lsof -ti:$port | xargs kill -9 2>/dev/null || true
        sleep 0.5
    fi
done

echo -e "${GREEN}[$(date +%H:%M:%S)] 启动主控端（自动模式）...${NC}"
RUST_LOG=screenshare=debug,info npm run tauri:dev:controller > "$CTRL_LOG" 2>&1 &
CTRL_PID=$!

echo -e "${GREEN}[$(date +%H:%M:%S)] 等待主控端启动（10秒）...${NC}"
sleep 10

# 检查主控端是否正常
if ! kill -0 $CTRL_PID 2>/dev/null; then
    echo -e "${RED}主控端启动失败！${NC}"
    echo "最后 20 行日志："
    tail -20 "$CTRL_LOG"
    exit 1
fi

# 检查主控端是否成功启动服务器
if grep -q "Server started successfully" "$CTRL_LOG" 2>/dev/null; then
    echo -e "${GREEN}✓ 主控端服务器已启动${NC}"
else
    echo -e "${YELLOW}⚠ 等待主控端服务器启动...${NC}"
    sleep 10
fi

echo -e "${GREEN}[$(date +%H:%M:%S)] 启动被控端（自动连接模式）...${NC}"
RUST_LOG=screenshare=debug,info npm run tauri:dev:agent > "$AGENT_LOG" 2>&1 &
AGENT_PID=$!

echo -e "${GREEN}[$(date +%H:%M:%S)] 等待被控端连接（10秒）...${NC}"
sleep 10

# 检查被控端是否正常
if ! kill -0 $AGENT_PID 2>/dev/null; then
    echo -e "${RED}被控端启动失败！${NC}"
    tail -20 "$AGENT_LOG"
    kill $CTRL_PID 2>/dev/null
    exit 1
fi

echo ""
echo -e "${CYAN}================================================${NC}"
echo -e "${CYAN}  开始监控日志（60秒）...${NC}"
echo -e "${CYAN}================================================${NC}"

# 监控 60 秒，收集问题
ERRORS=()
WARNINGS=()
KEYFRAME_RECEIVED=false
FRAME_RENDERED=false
CONNECTION_OK=false

for i in $(seq 1 12); do
    sleep 5
    echo -ne "\r监控中... ${i}/12 (${YELLOW}$(( i * 5 ))s${NC})"

    # 检查连接状态
    if grep -q "Agent connected successfully" "$CTRL_LOG" 2>/dev/null; then
        CONNECTION_OK=true
    fi

    # 检查关键帧
    if grep -q "keyframe=true" "$CTRL_LOG" 2>/dev/null; then
        KEYFRAME_RECEIVED=true
    fi

    # 检查错误
    while IFS= read -r line; do
        ERRORS+=("$line")
    done < <(grep -E "ERROR|error\[|panicked|FAILED" "$CTRL_LOG" "$AGENT_LOG" 2>/dev/null | grep -v "^Binary\|^$" | tail -5)

    # 检查警告
    while IFS= read -r line; do
        WARNINGS+=("$line")
    done < <(grep "WARN\|warning" "$CTRL_LOG" "$AGENT_LOG" 2>/dev/null | grep -v "unused\|dead_code\|^Binary" | tail -3)
done

echo ""
echo ""

# 生成报告
{
    echo "# 自动测试报告"
    echo "时间: $(date)"
    echo ""
    echo "## 测试结果"
    echo ""
    echo "| 检查项 | 结果 |"
    echo "|--------|------|"
    echo "| 主控端启动 | $(kill -0 $CTRL_PID 2>/dev/null && echo '✅ 正常' || echo '❌ 失败') |"
    echo "| 被控端启动 | $(kill -0 $AGENT_PID 2>/dev/null && echo '✅ 正常' || echo '❌ 失败') |"
    echo "| 连接建立 | $($CONNECTION_OK && echo '✅ 成功' || echo '❌ 未建立') |"
    echo "| 关键帧接收 | $($KEYFRAME_RECEIVED && echo '✅ 已接收' || echo '❌ 未接收') |"
    echo ""

    if [ ${#ERRORS[@]} -gt 0 ]; then
        echo "## ❌ 发现错误"
        echo '```'
        printf '%s\n' "${ERRORS[@]}" | sort -u | head -10
        echo '```'
    fi

    if [ ${#WARNINGS[@]} -gt 0 ]; then
        echo "## ⚠️ 警告"
        echo '```'
        printf '%s\n' "${WARNINGS[@]}" | sort -u | head -5
        echo '```'
    fi

    echo ""
    echo "## 日志文件"
    echo "- 主控端: \`$CTRL_LOG\`"
    echo "- 被控端: \`$AGENT_LOG\`"
} > "$REPORT"

# 输出报告
echo -e "${CYAN}================================================${NC}"
echo -e "${CYAN}  测试报告${NC}"
echo -e "${CYAN}================================================${NC}"
cat "$REPORT"
echo ""

# 判断是否需要自动处理
HAS_ISSUES=false

if ! $CONNECTION_OK; then
    HAS_ISSUES=true
    echo -e "${RED}❌ 问题：连接未建立${NC}"
    echo "  → 检查主控端是否成功启动服务器"
    echo "  → 主控端日志: grep 'start_server\|Server started' $CTRL_LOG"
fi

if ! $KEYFRAME_RECEIVED; then
    HAS_ISSUES=true
    echo -e "${RED}❌ 问题：未收到关键帧${NC}"
    echo "  → 检查被控端是否在发送帧"
    echo "  → 被控端日志: grep 'Keyframe\|frame_sender' $AGENT_LOG"
fi

if [ ${#ERRORS[@]} -gt 0 ]; then
    HAS_ISSUES=true
    echo -e "${RED}❌ 发现运行时错误，请查看报告${NC}"
fi

echo ""
if $HAS_ISSUES; then
    echo -e "${RED}================================================${NC}"
    echo -e "${RED}  ⚠️  发现问题，请查看上方报告和日志文件${NC}"
    echo -e "${RED}================================================${NC}"
    echo ""
    echo "快速诊断命令："
    echo "  grep -E 'ERROR|WARN|keyframe' $CTRL_LOG | tail -20"
    echo "  grep -E 'ERROR|WARN|connect' $AGENT_LOG | tail -20"
else
    echo -e "${GREEN}================================================${NC}"
    echo -e "${GREEN}  ✅ 基础测试通过！${NC}"
    echo -e "${GREEN}  请查看两个应用窗口，确认画面是否正常显示${NC}"
    echo -e "${GREEN}================================================${NC}"
    echo ""
    echo -e "${YELLOW}请检查：${NC}"
    echo "  1. 主控端网格视图是否显示被控端画面"
    echo "  2. 画面是否实时更新（不是静止图像）"
    echo "  3. 连接列表是否显示被控端设备"
    echo ""
    echo -e "${YELLOW}测试完成后，请告诉我：${NC}"
    echo "  - 画面是否正常显示"
    echo "  - 是否有延迟或卡顿"
    echo "  - 任何异常现象"
fi

echo ""
echo "按 Enter 停止所有进程并退出..."
read -r

echo "停止所有进程..."
kill $CTRL_PID $AGENT_PID 2>/dev/null || true
pkill -f "screenshare" 2>/dev/null || true
pkill -f "vite" 2>/dev/null || true
echo -e "${GREEN}完成。日志保存在: $LOG_DIR${NC}"
