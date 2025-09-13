#!/bin/bash

# 快速启动脚本
echo "🚀 WASM 视频转图片工具 - 快速启动"
echo ""

# 检查是否已构建
if [ ! -f "pkg/wasm_video2img_bg.wasm" ]; then
    echo "⚠️  检测到未构建，正在构建项目..."
    echo ""
    ./build-dev.sh
    echo ""
fi

# 检查端口是否被占用
PORT=8000
while lsof -Pi :$PORT -sTCP:LISTEN -t >/dev/null ; do
    echo "⚠️  端口 $PORT 被占用，尝试端口 $((PORT+1))"
    PORT=$((PORT+1))
done

echo "🌐 启动服务器在端口 $PORT"
echo "📱 请在浏览器中访问: http://localhost:$PORT"
echo "⏹️  按 Ctrl+C 停止服务器"
echo ""

# 启动服务器
cd pkg && python3 -m http.server $PORT
