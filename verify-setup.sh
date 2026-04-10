#!/bin/bash

# 项目设置验证脚本

echo "========================================="
echo "ScreenShare 项目设置验证"
echo "========================================="
echo ""

# 颜色定义
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 检查函数
check_command() {
    if command -v $1 &> /dev/null; then
        echo -e "${GREEN}✓${NC} $1 已安装: $(command -v $1)"
        return 0
    else
        echo -e "${RED}✗${NC} $1 未安装"
        return 1
    fi
}

check_file() {
    if [ -f "$1" ]; then
        echo -e "${GREEN}✓${NC} 文件存在: $1"
        return 0
    else
        echo -e "${RED}✗${NC} 文件缺失: $1"
        return 1
    fi
}

check_dir() {
    if [ -d "$1" ]; then
        echo -e "${GREEN}✓${NC} 目录存在: $1"
        return 0
    else
        echo -e "${RED}✗${NC} 目录缺失: $1"
        return 1
    fi
}

# 1. 检查开发工具
echo "1. 检查开发工具"
echo "-------------------"
check_command node
check_command npm
check_command cargo
check_command rustc
echo ""

# 2. 检查版本
echo "2. 检查版本"
echo "-------------------"
echo "Node.js: $(node --version)"
echo "npm: $(npm --version)"
echo "Rust: $(rustc --version)"
echo "Cargo: $(cargo --version)"
echo ""

# 3. 检查项目文件
echo "3. 检查项目文件"
echo "-------------------"
check_file "package.json"
check_file "tsconfig.json"
check_file "vite.config.ts"
check_file "tailwind.config.js"
check_file "src-tauri/Cargo.toml"
check_file "src-tauri/tauri.conf.json"
check_file "README.md"
check_file "DEVELOPMENT.md"
echo ""

# 4. 检查源代码目录
echo "4. 检查源代码目录"
echo "-------------------"
check_dir "src"
check_dir "src-tauri/src"
check_dir "src-tauri/src/capture"
check_dir "src-tauri/src/network"
check_dir "src-tauri/src/codec"
check_dir "src-tauri/icons"
echo ""

# 5. 检查依赖安装
echo "5. 检查依赖安装"
echo "-------------------"
if [ -d "node_modules" ]; then
    echo -e "${GREEN}✓${NC} Node.js 依赖已安装"
else
    echo -e "${YELLOW}!${NC} Node.js 依赖未安装，运行: npm install"
fi
echo ""

# 6. 检查构建输出
echo "6. 检查构建输出"
echo "-------------------"
if [ -d "dist" ]; then
    echo -e "${GREEN}✓${NC} 前端构建目录存在"
else
    echo -e "${YELLOW}!${NC} 前端未构建，运行: npm run build"
fi

if [ -f "src-tauri/target/debug/screenshare-agent-cli" ]; then
    echo -e "${GREEN}✓${NC} CLI 工具已构建"
else
    echo -e "${YELLOW}!${NC} CLI 工具未构建，运行: cargo build --bin screenshare-agent-cli"
fi
echo ""

# 7. 测试 CLI 工具
echo "7. 测试 CLI 工具"
echo "-------------------"
if [ -f "src-tauri/target/debug/screenshare-agent-cli" ]; then
    echo "运行 CLI 工具 --version:"
    ./src-tauri/target/debug/screenshare-agent-cli --version
else
    echo -e "${YELLOW}!${NC} CLI 工具未构建，跳过测试"
fi
echo ""

# 8. 总结
echo "========================================="
echo "验证完成！"
echo "========================================="
echo ""
echo "下一步："
echo "  1. 启动开发服务器: npm run tauri:dev"
echo "  2. 构建应用: npm run tauri:build"
echo "  3. 查看开发指南: cat DEVELOPMENT.md"
echo ""
