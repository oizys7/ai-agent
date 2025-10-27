# AG 使用指南

## 安装

从源码安装：

```bash
git clone https://github.com/yourusername/ag.git
cd ag
cargo install --path .
```

或使用Cargo直接安装：

```bash
cargo install ag
```

## 配置

### 方法1：使用命令行配置

```bash
# 设置API密钥
ag config set api_key "your-openai-api-key"

# 设置API基础URL（可选，默认为OpenAI）
ag config set api_base "https://api.openai.com/v1"

# 设置默认模型（可选，默认为gpt-3.5-turbo）
ag config set model "gpt-4"

# 查看所有配置
ag config show
```

### 方法2：使用环境变量

```bash
export AG_API_KEY="your-api-key"
export AG_API_BASE="https://api.openai.com/v1"
export AG_MODEL="gpt-3.5-turbo"
export AG_MAX_TOKENS="2048"
export AG_TEMPERATURE="0.7"
export AG_TIMEOUT="30"
```

### 方法3：使用配置文件

创建配置文件 `~/.config/ag/config.toml`：

```toml
api_key = "your-api-key-here"
api_base = "https://api.openai.com/v1"
model = "gpt-3.5-turbo"
max_tokens = 2048
temperature = 0.7
timeout = 30
```

## 使用方法

### 1. 交互式聊天

```bash
ag chat
```

这将启动交互式聊天模式，你可以直接与AI进行对话。

在聊天模式中，你可以使用以下命令：
- `help` - 显示帮助信息
- `clear` - 清除屏幕
- `exit` 或 `quit` - 退出程序

### 2. 单次提问

```bash
ag ask "你好，请介绍一下你自己"
```

### 3. 文件分析

```bash
# 分析单个文件
ag analyze src/main.rs

# 使用指定模型分析文件
ag analyze src/main.rs --model gpt-4
```

文件分析功能支持多种文件类型：
- 编程语言：.rs, .py, .js, .ts, .java, .cpp, .c, .go 等
- 配置文件：.json, .yaml, .toml, .xml 等
- 文档：.md, .txt 等
- 脚本：.sh, .ps1, .bat 等

### 4. 配置管理

```bash
# 设置配置项
ag config set api_key "new-api-key"

# 获取配置项
ag config get api_key

# 显示所有配置
ag config show

# 重置配置
ag config reset
```

## 支持的AI服务

### OpenAI

```bash
ag config set api_base "https://api.openai.com/v1"
ag config set api_key "sk-..."
```

### Azure OpenAI

```bash
ag config set api_base "https://your-resource.openai.azure.com/"
ag config set api_key "your-azure-api-key"
ag config set model "gpt-35-turbo"
```

### 本地模型 (Ollama)

```bash
ag config set api_base "http://localhost:11434/v1"
ag config set model "llama2"
```

### 其他兼容OpenAI API的服务

只需设置相应的 `api_base` 和 `api_key` 即可。

## 高级用法

### 1. 管道操作

```bash
# 将命令输出作为问题
echo "解释这个命令" | ag ask

# 将文件内容作为上下文
cat code.py | ag ask "这段代码有什么问题？"
```

### 2. 脚本中使用

```bash
#!/bin/bash

# 获取代码审查
ag ask "请审查以下代码：" < $1

# 分析配置文件
ag analyze /etc/nginx/nginx.conf
```

### 3. 环境变量

```bash
# 临时使用不同的模型
AG_MODEL=gpt-4 ag ask "使用GPT-4回答这个问题"

# 临时使用不同的API服务
AG_API_BASE=https://api.custom-service.com/v1 ag ask "使用自定义API回答"
```

## 故障排除

### 1. API密钥错误

确保正确设置了API密钥：

```bash
ag config set api_key "your-correct-api-key"
```

### 2. 网络连接问题

检查网络连接和API端点是否正确：

```bash
# 测试API连接
curl -H "Authorization: Bearer $AG_API_KEY" "$AG_API_BASE/models"
```

### 3. 配置文件问题

查看当前配置：

```bash
ag config show
```

重置配置：

```bash
ag config reset
```

### 4. 文件分析失败

确保文件存在且不是二进制文件：

```bash
# 检查文件类型
file your-file.txt

# 如果是二进制文件，无法进行分析
```

## 最佳实践

1. **API密钥安全**：不要在代码或公共版本控制系统中暴露API密钥
2. **文件大小限制**：建议分析小于10MB的文件
3. **模型选择**：根据任务复杂度选择合适的模型
4. **成本控制**：监控API使用量，设置合理的max_tokens限制
5. **上下文管理**：在长时间对话中，适时使用clear命令重置上下文

## 示例场景

### 代码审查

```bash
ag analyze --model gpt-4 src/main.rs
```

### 学习新概念

```bash
ag ask "请用简单的语言解释什么是微服务架构？"
```

### 调试代码

```bash
ag ask "我的Python程序出现了ImportError，可能的原因是什么？"
```

### 文档生成

```bash
ag analyze README.md --model gpt-4
```