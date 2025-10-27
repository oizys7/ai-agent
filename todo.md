# Rust AI Agent助手 - 实施待办事项

## 项目概述
使用Rust语言开发一个遵循Unix哲学的AI agent助手，支持多AI供应商，通过命令行接口、配置文件驱动和管道组合进行交互。
提供跨平台使用的支持，但是以Linux为主。

---

## 第一阶段：项目基础架构

### 1.1 项目初始化
- [x] 创建Cargo项目：`cargo new ag --bin`
- [ ] 配置Cargo.toml基础依赖
  - [ ] tokio (异步运行时)
  - [ ] serde (序列化/反序列化)
  - [ ] serde_json (JSON支持)
  - [ ] reqwest (HTTP客户端)
  - [ ] clap (命令行参数解析)
  - [ ] anyhow (错误处理)
  - [ ] config (配置管理)
  - [ ] toml (TOML配置文件支持)
- [ ] 设置基本的错误处理框架
- [x] 创建基本的目录结构
  ```
  ag/
  ├── src/
  │   ├── main.rs
  │   ├── lib.rs
  │   ├── providers/
  │   ├── config/
  │   ├── models/
  │   └── cli/
  ├── tests/
  ├── examples/
  └── config/
  ```

### 1.2 核心抽象设计
- [ ] 定义AI Provider trait接口
  ```rust
  trait AIProvider {
      async fn chat(&self, request: ChatRequest) -> Result<ChatResponse>;
      async fn stream_chat(&self, request: ChatRequest) -> Result<Pin<Box<dyn Stream<Item = String>>>>;
  }
  ```
- [ ] 设计配置文件结构（TOML格式）
- [ ] 创建统一的请求/响应数据模型
  - [ ] ChatRequest结构
  - [ ] ChatResponse结构
  - [ ] Message结构
  - [ ] ToolCall结构（为未来扩展预留）

### 1.3 命令行接口基础
- [ ] 使用clap构建CLI框架
  - [ ] 定义主命令`ag`
  - [ ] 子命令：`chat`, `config`, `provider`, `history`
- [ ] 实现参数验证和帮助系统
- [ ] 添加标准输出格式化器
  - [ ] 普通文本输出
  - [ ] JSON格式输出
  - [ ] 简洁模式输出

---

## 第二阶段：AI提供商实现

### 2.1 多供应商支持架构
- [ ] 实现Provider注册机制
- [ ] 创建OpenAI provider
  - [ ] 实现OpenAI API客户端
  - [ ] 支持GPT-3.5和GPT-4模型
  - [ ] 处理API限制和错误
- [ ] 实现Anthropic Claude provider
  - [ ] 实现Claude API客户端
  - [ ] 支持Claude-3模型系列
  - [ ] 处理API限制和错误
- [ ] 为本地模型预留接口
  - [ ] 定义LocalProvider trait
  - [ ] 设计本地模型通信协议（如Ollama）

### 2.2 配置系统
- [ ] 实现配置文件解析
  ```toml
  [default]
  provider = "openai"
  model = "gpt-3.5-turbo"

  [providers.openai]
  api_key = "your-api-key"
  base_url = "https://api.openai.com/v1"

  [providers.anthropic]
  api_key = "your-api-key"
  base_url = "https://api.anthropic.com"
  ```
- [ ] 支持环境变量配置
  - [ ] AG_OPENAI_API_KEY
  - [ ] AG_ANTHROPIC_API_KEY
  - [ ] AG_DEFAULT_PROVIDER
- [ ] 提供配置验证和默认值
- [ ] 实现配置文件热重载

---

## 第三阶段：核心功能

### 3.1 基础对话功能
- [ ] 实现简单的文本对话
  - [ ] `ag chat "你的问题"`
  - [ ] 交互式对话模式
  - [ ] 多行输入支持
- [ ] 支持上下文管理
  - [ ] 会话历史记录
  - [ ] 上下文窗口管理
  - [ ] 自动截断长上下文
- [ ] 添加流式响应支持
  - [ ] 实时显示AI响应
  - [ ] 支持中断和继续

### 3.2 Unix管道集成
- [ ] 支持从stdin读取输入
  ```bash
  cat file.txt | ag chat "分析这段文本"
  echo "问题" | ag chat --format json
  ```
- [ ] 实现结构化输出（JSON）
  - [ ] 标准化响应格式
  - [ ] 错误信息格式化
  - [ ] 元数据输出（token使用、响应时间等）
- [ ] 添加管道组合示例
  - [ ] 与grep、awk等工具组合使用
  - [ ] 输出重定向和文件处理示例

---

## 第四阶段：增强功能

### 4.1 会话管理
- [ ] 实现会话持久化
  - [ ] 本地存储会话历史
  - [ ] 会话命名和分类
  - [ ] 会话搜索和过滤
- [ ] 支持历史记录查看
  - [ ] `ag history list`
  - [ ] `ag history show <session-id>`
  - [ ] `ag history search <keyword>`
- [ ] 添加会话导出功能
  - [ ] 导出为Markdown格式
  - [ ] 导出为JSON格式
  - [ ] 导出会话摘要

### 4.2 模板和提示词管理
- [ ] 实现提示词模板系统
  ```handlebars
  # templates/code-review.hbs
  你是一个专业的代码审查专家。请审查以下{{language}}代码：

  {{code}}

  请重点关注：
  1. 代码质量
  2. 性能问题
  3. 安全漏洞
  4. 最佳实践
  ```
- [ ] 支持自定义模板
  - [ ] 用户模板目录
  - [ ] 模板验证
  - [ ] 模板变量替换
- [ ] 添加常用模板库
  - [ ] 代码审查模板
  - [ ] 文档生成模板
  - [ ] 调试助手模板
  - [ ] 学习辅导模板

---

## 第五阶段：工具生态系统

### 5.1 插件系统设计
- [ ] 定义插件接口
  ```rust
  trait Plugin {
      fn name(&self) -> &str;
      fn description(&self) -> &str;
      async fn execute(&self, input: &str, context: &Context) -> Result<String>;
  }
  ```
- [ ] 实现动态加载机制
  - [ ] 支持WebAssembly插件
  - [ ] 支持动态库插件
  - [ ] 插件沙箱执行
- [ ] 创建示例插件
  - [ ] 文件操作插件
  - [ ] 网络请求插件
  - [ ] 数据处理插件

### 5.2 外部工具集成
- [ ] 支持调用外部命令
  - [ ] 安全的命令执行
  - [ ] 输入输出处理
  - [ ] 超时和资源限制
- [ ] 实现结果处理和格式化
  - [ ] 结构化数据提取
  - [ ] 错误处理和重试
  - [ ] 结果缓存机制
- [ ] 添加安全控制机制
  - [ ] 命令白名单
  - [ ] 权限管理
  - [ ] 审计日志

---

## 第六阶段：优化和部署

### 6.1 性能优化
- [ ] 异步处理优化
  - [ ] 连接池管理
  - [ ] 并发请求处理
  - [ ] 背压控制
- [ ] 内存使用优化
  - [ ] 流式处理大文件
  - [ ] 缓存策略优化
  - [ ] 内存泄漏检查
- [ ] 错误恢复机制
  - [ ] 自动重试策略
  - [ ] 降级处理
  - [ ] 故障转移

### 6.2 文档和测试
- [ ] 编写使用文档
  - [ ] README.md（安装和快速开始）
  - [ ] 用户手册（详细功能说明）
  - [ ] API文档（开发者参考）
- [ ] 添加单元测试和集成测试
  - [ ] 核心功能单元测试
  - [ ] API集成测试
  - [ ] 端到端测试
- [ ] 创建示例和教程
  - [ ] 基础使用示例
  - [ ] 高级配置示例
  - [ ] 插件开发教程

### 6.3 打包和分发
- [ ] 构建二进制发布包
  - [ ] release构建配置
  - [ ] 依赖最小化
  - [ ] 二进制压缩优化
- [ ] 支持多平台编译
  - [ ] Linux (x86_64, ARM64)
  - [ ] macOS (Intel, Apple Silicon)
  - [ ] Windows (x86_64)
- [ ] 准备安装脚本
  - [ ] 自动安装脚本
  - [ ] 包管理器支持（brew, apt, chocolatey）
  - [ ] 更新机制

---

## 技术栈总结

### 核心依赖
- **运行时**: tokio
- **HTTP客户端**: reqwest
- **CLI**: clap
- **序列化**: serde + serde_json + toml
- **配置**: config
- **错误处理**: anyhow + thiserror
- **日志**: tracing + tracing-subscriber
- **异步流**: futures + tokio-stream

### 开发工具
- **测试**: tokio-test + mockito
- **代码格式化**: rustfmt
- **代码检查**: clippy
- **文档生成**: cargo doc

### 可选依赖
- **WebAssembly**: wasmtime
- **加密**: ring
- **压缩**: flate2
- **数据库**: sled (本地存储)

---

## Unix哲学应用

1. **做好一件事**: 专注于AI对话和文本处理
2. **程序协作**: 通过管道和标准输入输出与其他工具组合
3. **文本接口**: 所有配置和输出都基于文本格式
4. **保持简单**: 最小化依赖，核心功能简洁明了
5. **模块化设计**: 每个组件都可以独立使用和测试

---

## 时间线估算

- **第一阶段**: 1-2周（项目基础）
- **第二阶段**: 2-3周（AI提供商）
- **第三阶段**: 2-3周（核心功能）
- **第四阶段**: 2-3周（增强功能）
- **第五阶段**: 3-4周（工具生态）
- **第六阶段**: 2-3周（优化部署）

**总计**: 12-18周（约3-4.5个月）