#!/bin/bash

# 生产环境构建脚本
echo "🚀 生产环境构建 WASM 模块..."

# 检查依赖
echo "📋 检查构建依赖..."

if ! command -v wasm-pack &> /dev/null; then
    echo "❌ 错误: wasm-pack 未安装"
    echo "安装命令: curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh"
    exit 1
fi

if ! command -v wasm-opt &> /dev/null; then
    echo "⚠️  警告: wasm-opt 未安装，将跳过额外优化"
    echo "安装命令: npm install -g binaryen"
fi

# 添加 wasm32 目标
echo "🎯 添加 wasm32 目标..."
rustup target add wasm32-unknown-unknown

# 清理之前的构建
echo "🧹 清理之前的构建..."
rm -rf pkg/ target/wasm32-unknown-unknown/

# 设置优化环境变量
export RUSTFLAGS="-C opt-level=z -C lto=fat -C codegen-units=1 -C panic=abort -C overflow-checks=off"

# 构建 WASM 包
echo "🔨 构建 WASM 包..."
wasm-pack build \
    --target web \
    --out-dir pkg \
    --release \
    --no-typescript \
    --no-pack \
    -- --features wee_alloc

# 检查构建是否成功
if [ ! -f "pkg/wasm_video2img_bg.wasm" ]; then
    echo "❌ 构建失败！"
    exit 1
fi

# 显示构建后的文件大小
echo ""
echo "📊 构建后文件大小:"
WASM_SIZE=$(du -h pkg/wasm_video2img_bg.wasm | cut -f1)
JS_SIZE=$(du -h pkg/wasm_video2img.js | cut -f1)
echo "WASM 文件: $WASM_SIZE"
echo "JS 文件: $JS_SIZE"

# 运行 wasm-opt 优化
if command -v wasm-opt &> /dev/null; then
    echo ""
    echo "⚡ 运行 wasm-opt 优化..."
    wasm-opt \
        -Oz \
        --enable-bulk-memory \
        --enable-reference-types \
        --enable-simd \
        --strip-debug \
        --strip-producers \
        --strip-dwarf \
        --strip-names \
        --converge \
        pkg/wasm_video2img_bg.wasm \
        -o pkg/wasm_video2img_bg.wasm
    echo "wasm-opt 优化完成"
else
    echo "⏭️  跳过 wasm-opt 优化"
fi

# 创建压缩版本（用于生产环境）
echo ""
echo "📦 创建生产版本..."

# 创建压缩的 JS 文件
if command -v terser &> /dev/null; then
    echo "压缩 JavaScript 文件..."
    terser pkg/wasm_video2img.js -o pkg/wasm_video2img.min.js -c -m
    JS_MIN_SIZE=$(du -h pkg/wasm_video2img.min.js | cut -f1)
    echo "压缩后 JS 文件: $JS_MIN_SIZE"
else
    echo "⚠️  terser 未安装，跳过 JS 压缩"
    echo "安装命令: npm install -g terser"
fi

# 创建 gzip 压缩版本
if command -v gzip &> /dev/null; then
    echo "创建 gzip 压缩版本..."
    gzip -c pkg/wasm_video2img_bg.wasm > pkg/wasm_video2img_bg.wasm.gz
    GZIP_SIZE=$(du -h pkg/wasm_video2img_bg.wasm.gz | cut -f1)
    echo "Gzip 压缩 WASM: $GZIP_SIZE"
fi

# 显示最终结果
echo ""
echo "✅ 构建完成！"
echo "📁 输出目录: pkg/"
echo ""
echo "📋 文件列表:"
ls -lh pkg/

echo ""
echo "🌐 启动开发服务器:"
echo "cd pkg && python3 -m http.server 8000"
echo ""
echo "📈 性能提示:"
echo "- 生产环境建议使用 gzip 压缩版本"
echo "- 可以配置服务器启用 Brotli 压缩获得更好效果"
echo "- 考虑使用 CDN 加速 WASM 文件加载"
