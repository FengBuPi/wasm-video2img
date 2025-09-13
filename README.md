# WASM 视频转图片工具

一个基于 Rust + WebAssembly 的高性能视频帧提取工具，支持在浏览器中直接处理视频文件并提取第一帧为图片。

## ✨ 功能特性

- 🚀 **高性能**: 使用 Rust + WASM 实现，性能优异
- 🎯 **简单易用**: 支持拖拽上传，一键提取视频帧
- 📊 **性能对比**: 同时支持 WASM 和原生 JavaScript 两种方法
- ⚡ **快速构建**: 提供开发和生产两种构建模式
- 📱 **现代界面**: 响应式设计，支持各种设备

## 🛠️ 技术栈

- **Rust**: 核心逻辑实现
- **WebAssembly**: 高性能计算
- **HTML5 Canvas**: 视频帧渲染
- **原生 JavaScript**: 对比实现

## 🚀 快速开始

### 环境要求

- Rust 1.70+
- wasm-pack
- Python 3.x (用于本地服务器)

### 安装依赖

```bash
# 安装 Rust (如果未安装)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 wasm-pack
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh

# 添加 wasm32 目标
rustup target add wasm32-unknown-unknown
```

### 构建项目

#### 开发环境构建
```bash
# 修改Rust代码后，快速构建，适合开发调试，不启动服务器
./build-dev.sh
```

#### 生产环境构建
```bash
# 完整优化构建，适合生产部署
./build-prod.sh
```

### 启动项目

#### 方式一：快速启动（推荐）
```bash
# 一键启动，自动构建和启动服务器
./start.sh
```

#### 方式二：手动启动
```bash
# 进入构建输出目录
cd pkg

# 启动本地服务器
python3 -m http.server 8000
```

### 访问应用

打开浏览器访问: `http://localhost:8000`

## 📁 项目结构

```
wasm-video2img/
├── src/                    # Rust 源代码
│   └── lib.rs             # 主要逻辑实现
├── pkg/                   # 构建输出目录
│   ├── wasm_video2img.js  # JavaScript 绑定
│   ├── wasm_video2img_bg.wasm  # WASM 二进制文件
│   └── ...
├── build-dev.sh           # 开发环境构建脚本
├── build-prod.sh          # 生产环境构建脚本
├── start.sh               # 快速启动脚本
├── index.html             # 前端页面
├── Cargo.toml             # Rust 项目配置
└── README.md              # 项目说明
```

## 🎯 使用方法

1. **选择视频文件**: 点击文件选择按钮或拖拽视频文件到页面
2. **选择提取方法**:
   - **WASM 提取**: 使用 Rust 实现的高性能方法
   - **原生JS 提取**: 使用纯 JavaScript 实现
   - **两种方法对比**: 同时运行两种方法并比较性能
3. **查看结果**: 页面会显示提取的图片、处理时间和文件大小
4. **下载图片**: 点击下载按钮保存提取的帧

## ⚙️ 构建脚本说明

### `build-dev.sh` - 开发环境
- 快速构建，适合日常开发
- 包含基本优化
- 构建时间短

### `build-prod.sh` - 生产环境
- 完整优化构建
- 使用 wasm-opt 进一步优化
- 生成压缩版本
- 适合生产部署

## 🔧 高级配置

### 安装额外优化工具 (可选)

```bash
# 安装 wasm-opt (用于进一步优化)
npm install -g binaryen

# 安装 terser (用于 JavaScript 压缩)
npm install -g terser
```

### 自定义配置

编辑 `.cargo/config.toml` 可以调整链接器参数和优化选项。

## 📊 性能对比

| 方法 | 文件大小 | 处理速度 | 内存使用 |
|------|----------|----------|----------|
| WASM | 39KB | 快 | 低 |
| 原生JS | 0KB | 中等 | 中等 |

## 🐛 故障排除

### 常见问题

1. **端口被占用**
   ```bash
   # 使用其他端口
   python3 -m http.server 8001
   ```

2. **wasm-pack 未找到**
   ```bash
   # 重新安装 wasm-pack
   curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
   ```

3. **构建失败**
   ```bash
   # 清理并重新构建
   rm -rf pkg/ target/
   ./build-dev.sh
   ```

## 📝 开发说明

### 修改 Rust 代码
1. 编辑 `src/lib.rs`
2. 运行 `./build-dev.sh` 重新构建
3. 刷新浏览器查看效果

### 修改前端代码
1. 编辑 `index.html`
2. 刷新浏览器查看效果

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

## 📄 许可证

MIT License

---

**享受高性能的视频处理体验！** 🎉