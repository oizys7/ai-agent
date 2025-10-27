# AG - AI Agent CLI工具

<div align="center">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/License-MIT-blue?style=for-the-badge" alt="MIT License">
  <img src="https://img.shields.io/badge/Version-0.1.0-green?style=for-the-badge" alt="Version">
</div>

一个基于Rust开发的AI命令行助手工具，支持多模型API和文件分析功能。

## ✨ 功能特性

- 🤖 **多模型支持**: 兼容OpenAI API的服务
- 💬 **交互式对话**: 支持连续对话和上下文管理
- 📁 **智能文件分析**: 支持多种编程语言和文档格式
- ⚙️ **灵活配置**: 支持命令行、环境变量和配置文件
- 🎨 **现代界面**: 美观的终端用户体验
- 🔄 **流式响应**: 支持实时流式输出
- 🛡️ **安全可靠**: 完善的错误处理和日志系统

## 🚀 快速开始

### 安装

#### 方法1：从源码编译

```bash
git clone https://github.com/yourusername/ag.git
cd ag
cargo install --path .
```

#### 方法2：使用Cargo安装

```bash
cargo install ag
```

### 配置

首次使用前需要配置API密钥：

```bash
# 设置OpenAI API密钥
ag config set api_key "sk-your-api-key-here"

# 查看配置
ag config show
```

> 💡 **提示**: 你也可以使用环境变量 `AG_API_KEY` 设置API密钥

### 基本使用

1. **启动交互式对话**
   ```bash
   ag chat
   ```

2. **单次提问**
   ```bash
   ag ask "请解释什么是Rust的所有权系统？"
   ```

3. **分析文件**
   ```bash
   ag analyze src/main.rs
   ```

## 📖 详细使用说明

### 命令参考

| 命令 | 描述 | 示例 |
|------|------|------|
| `chat` | 启动交互式对话 | `ag chat` |
| `ask` | 单次提问 | `ag ask "问题"` |
| `analyze` | 分析文件 | `ag analyze file.py` |
| `config` | 配置管理 | `ag config set api_key "key"` |

### 配置选项

| 配置项 | 描述 | 默认值 |
|--------|------|--------|
| `api_key` | API密钥 | 环境变量`AG_API_KEY` |
| `api_base` | API基础URL | `https://api.openai.com/v1` |
| `model` | 默认模型 | `gpt-3.5-turbo` |
| `max_tokens` | 最大令牌数 | `2048` |
| `temperature` | 温度参数 | `0.7` |
| `timeout` | 超时时间(秒) | `30` |

### 支持的AI服务

#### OpenAI
```bash
ag config set api_base "https://api.openai.com/v1"
ag config set api_key "sk-..."
```

#### Azure OpenAI
```bash
ag config set api_base "https://your-resource.openai.azure.com/"
ag config set model "gpt-35-turbo"
```

#### 本地模型 (Ollama)
```bash
ag config set api_base "http://localhost:11434/v1"
ag config set model "llama2"
```

### 文件分析支持

支持分析以下文件类型：
- **编程语言**: Rust (.rs), Python (.py), JavaScript (.js), TypeScript (.ts), Java, C++, Go 等
- **配置文件**: JSON, YAML, TOML, XML, INI
- **文档**: Markdown, TXT
- **脚本**: Shell, PowerShell, Batch

## 💡 使用技巧

### 1. 管道操作
```bash
echo "解释这个命令" | ag ask
cat code.py | ag ask "这段代码有什么问题？"
```

### 2. 脚本集成
```bash
#!/bin/bash
# 代码审查脚本
ag analyze $1 --model gpt-4
```

### 3. 临时配置
```bash
AG_MODEL=gpt-4 ag ask "使用GPT-4回答"
```

## 🛠️ 开发

### 环境要求
- Rust 1.70+
- Git

### 本地开发

```bash
git clone https://github.com/yourusername/ag.git
cd ag

# 构建
cargo build

# 运行测试
cargo test

# 开发模式运行
cargo run -- --help
```

### 项目结构

```
ag/
├── src/
│   ├── main.rs          # 程序入口
│   ├── cli/             # CLI模块
│   ├── config/          # 配置管理
│   ├── agent/           # AI Agent核心
│   ├── file_analyzer/   # 文件分析
│   ├── ui/              # 用户界面
│   └── utils/           # 工具模块
├── tests/               # 集成测试
├── examples/            # 示例文件
└── docs/                # 文档
```

### 运行测试

```bash
# 单元测试
cargo test

# 集成测试
cargo test --test integration_test

# 显示测试输出
cargo test -- --nocapture
```

## 📝 配置文件示例

创建 `~/.config/ag/config.toml`：

```toml
api_key = "sk-your-api-key"
api_base = "https://api.openai.com/v1"
model = "gpt-3.5-turbo"
max_tokens = 2048
temperature = 0.7
timeout = 30
```

## 🤝 贡献

欢迎贡献！请查看 [CONTRIBUTING.md](CONTRIBUTING.md) 了解详细信息。

### 贡献方式
- 🐛 报告Bug
- 💡 提出新功能建议
- 📝 改进文档
- 🔧 提交代码

## 📄 许可证

本项目采用 [MIT License](LICENSE)。

## 🙏 致谢

- [Clap](https://github.com/clap-rs/clap) - CLI参数解析
- [Tokio](https://github.com/tokio-rs/tokio) - 异步运行时
- [Reqwest](https://github.com/seanmonstar/reqwest) - HTTP客户端
- [Serde](https://github.com/serde-rs/serde) - 序列化支持
- [Console](https://github.com/console-rs/console) - 终端界面

## 📞 联系

- 📧 Email: your.email@example.com
- 🐛 Issues: [GitHub Issues](https://github.com/yourusername/ag/issues)
- 📖 文档: [在线文档](https://yourusername.github.io/ag)

---

<div align="center">
  <sub>用 ❤️ 和 🦀 制作</sub>
</div>