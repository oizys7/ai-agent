# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

这是一个使用 Rust 语言开发的 AI Agent 助手，遵循 Unix 哲学，支持多 AI 供应商，通过命令行接口、配置文件驱动和管道组合进行交互。

## 开发命令

### 构建和运行
- `cargo build` - 构建项目
- `cargo run -- --help` - 运行并查看帮助信息
- `cargo build --release` - 构建发布版本

### 测试和代码质量
- `cargo test` - 运行所有测试
- `cargo clippy` - 代码检查
- `cargo fmt` - 代码格式化
- `cargo doc` - 生成文档

## 项目架构

### 目录结构
```
ag/
├── src/
│   ├── main.rs          # 主入口点
│   ├── providers/       # AI供应商实现
│   │   ├── mod.rs       # 模块声明
│   │   └── openai.rs    # OpenAI provider（待实现）
│   ├── config/          # 配置管理（待添加）
│   ├── models/          # 数据模型（待添加）
│   └── cli/             # 命令行接口（待添加）
├── examples/
│   └── config.toml      # 配置文件示例
└── tests/               # 测试文件（待添加）
```

### 核心抽象
项目基于以下核心 trait 设计（尚未实现）：

```rust
trait AIProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse>;
    async fn stream_chat(&self, request: ChatRequest) -> Result<Pin<Box<dyn Stream<Item = String>>>>;
}
```

### 配置系统
配置文件使用 TOML 格式，支持多个 AI 供应商：

```toml
[default]
provider = "openai"
model = "gpt-3.5-turbo"

[providers.openai]
api_key = "your-api-key"
base_url = "https://api.openai.com/v1"
```

### 依赖管理
- **异步运行时**: tokio
- **HTTP客户端**: reqwest + async-openai
- **CLI**: clap
- **序列化**: serde + serde_json + toml
- **配置**: config
- **错误处理**: anyhow

### 命令行接口设计
计划使用以下命令结构：
- `ag chat "message"` - 发送消息
- `ag config` - 配置管理
- `ag provider` - 供应商管理
- `ag history` - 历史记录

### Unix 管道集成
支持以下使用模式：
```bash
cat file.txt | ag chat "分析这段文本"
echo "问题" | ag chat --format json
```

## 开发注意事项

### 开发阶段
项目目前处于第一阶段，基础结构刚刚搭建，大多数功能尚未实现。参考 `todo.md` 了解详细的开发计划。

### 错误处理
使用 `anyhow` 进行错误处理，所有异步函数应该返回 `Result<T>`。

### 异步编程
基于 tokio 异步运行时，所有 I/O 操作应该使用异步方式。

### 配置优先级
配置系统支持以下优先级（从高到低）：
1. 命令行参数
2. 环境变量
3. 配置文件
4. 默认值

### 代码风格
- 使用 rustfmt 进行代码格式化
- 使用 clippy 进行代码质量检查
- 遵循 Rust 官方命名约定

### 测试策略
- 单元测试：每个模块的核心功能
- 集成测试：AI provider 之间的交互
- 端到端测试：完整的命令行使用场景

## 扩展点

### AI 供应商
通过实现 `AIProvider` trait 添加新的供应商支持：
- Anthropic Claude
- Google Gemini
- 本地模型（Ollama）

### 插件系统
未来计划支持 WebAssembly 插件，允许用户扩展功能。

### 模板系统
计划支持 Handlebars 模板，用于提示词管理。