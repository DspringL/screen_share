@echo off
REM 一键构建脚本 - Windows

echo =========================================
echo 屏幕共享系统 - 构建脚本 (Windows)
echo =========================================
echo.

REM 安装依赖
echo 步骤 1/3: 安装依赖...
call npm install
if %errorlevel% neq 0 exit /b %errorlevel%
echo √ 依赖安装完成
echo.

REM 构建前端
echo 步骤 2/3: 构建前端...
call npm run build
if %errorlevel% neq 0 exit /b %errorlevel%
echo √ 前端构建完成
echo.

REM 构建 Tauri 应用
echo 步骤 3/3: 构建 Tauri 应用...
echo 构建 Windows 版本...
call npm run build:windows
if %errorlevel% neq 0 exit /b %errorlevel%

echo.
echo √ Windows 构建完成
echo 输出目录: src-tauri\target\release\bundle\
echo.
echo =========================================
echo 构建完成!
echo =========================================

pause
