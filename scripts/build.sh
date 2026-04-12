#!/bin/bash
# 一键构建脚本 - macOS 和 Windows

set -e

echo "========================================="
echo "屏幕共享系统 - 构建脚本"
echo "========================================="
echo ""

# 检查操作系统
OS="$(uname -s)"
case "${OS}" in
    Darwin*)    PLATFORM="macOS";;
    Linux*)     PLATFORM="Linux";;
    MINGW*|MSYS*|CYGWIN*)    PLATFORM="Windows";;
    *)          PLATFORM="Unknown";;
esac

echo "检测到平台: ${PLATFORM}"
echo ""

# 安装依赖
echo "步骤 1/3: 安装依赖..."
npm install
echo "✓ 依赖安装完成"
echo ""

# 构建前端
echo "步骤 2/3: 构建前端..."
npm run build
echo "✓ 前端构建完成"
echo ""

# 构建 Tauri 应用
echo "步骤 3/3: 构建 Tauri 应用..."

if [ "${PLATFORM}" = "macOS" ]; then
    echo "构建 macOS 版本..."
    
    # 检测当前架构
    ARCH="$(uname -m)"
    if [ "${ARCH}" = "arm64" ]; then
        echo "检测到 Apple Silicon，构建 ARM64 版本..."
        npm run build:macos-arm
    else
        echo "检测到 Intel，构建 x86_64 版本..."
        npm run build:macos-intel
    fi
    
    echo ""
    echo "✓ macOS 构建完成"
    echo "输出目录: src-tauri/target/release/bundle/"
    
elif [ "${PLATFORM}" = "Windows" ]; then
    echo "构建 Windows 版本..."
    npm run build:windows
    echo ""
    echo "✓ Windows 构建完成"
    echo "输出目录: src-tauri/target/release/bundle/"
    
elif [ "${PLATFORM}" = "Linux" ]; then
    echo "警告: Linux 平台支持已暂缓"
    echo "当前版本仅支持 macOS 和 Windows"
    exit 1
    
else
    echo "错误: 不支持的平台 ${PLATFORM}"
    exit 1
fi

echo ""
echo "========================================="
echo "构建完成!"
echo "========================================="
