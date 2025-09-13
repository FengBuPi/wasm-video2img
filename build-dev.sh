#!/bin/bash

# 开发环境构建脚本
echo "🚀 开发环境构建 WASM 模块..."

# 检查是否安装了 wasm-pack
if ! command -v wasm-pack &> /dev/null; then
    echo "错误: wasm-pack 未安装。请先安装:"
    echo "curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh"
    exit 1
fi

# 检查是否安装了 wasm32 目标
rustup target add wasm32-unknown-unknown

# 检查是否安装了 wasm-opt
if ! command -v wasm-opt &> /dev/null; then
    echo "警告: wasm-opt 未安装。建议安装以获得更好的优化效果:"
    echo "npm install -g binaryen"
fi

# 清理之前的构建
echo "清理之前的构建..."
rm -rf pkg/ target/wasm32-unknown-unknown/

# 构建 WASM 包 - 使用优化配置
echo "构建 WASM 包..."
wasm-pack build \
    --target web \
    --out-dir pkg \
    --release \
    --no-typescript \
    --no-pack

# 检查 wasm-opt 是否可用并进行额外优化
if command -v wasm-opt &> /dev/null; then
    echo "使用 wasm-opt 进行额外优化..."
    wasm-opt \
        -Os \
        --enable-simd \
        --enable-threads \
        --enable-bulk-memory \
        --enable-reference-types \
        --strip-debug \
        --strip-producers \
        pkg/wasm_video2img_bg.wasm \
        -o pkg/wasm_video2img_bg.wasm
    echo "wasm-opt 优化完成"
else
    echo "跳过 wasm-opt 优化（未安装）"
fi

# 显示文件大小信息
echo ""
echo "构建完成！WASM 文件信息:"
if [ -f "pkg/wasm_video2img_bg.wasm" ]; then
    WASM_SIZE=$(du -h pkg/wasm_video2img_bg.wasm | cut -f1)
    echo "WASM 文件大小: $WASM_SIZE"
fi

if [ -f "pkg/wasm_video2img.js" ]; then
    JS_SIZE=$(du -h pkg/wasm_video2img.js | cut -f1)
    echo "JS 文件大小: $JS_SIZE"
fi

echo ""
echo "使用以下命令启动开发服务器:"
echo "cd pkg && python3 -m http.server 8000"
