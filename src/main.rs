mod models;
mod providers;

use serde::de::Unexpected::Option;
use providers::{AIProvider, openai::OpenAIProvider};
use models::{ChatRequest, Message, MessageRole};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🤖 AI Agent 助手启动中...");

    // 创建 OpenAI Provider（使用模拟API密钥）
    let provider = OpenAIProvider::new(
        "f44e0012639844b59269ae89756f008d.qNj9MWPnuo69Lz2R".to_string(),
        Some("https://open.bigmodel.cn/api/paas/v4/".to_string()),
        Some("glm-4.6".to_string()),
    );

    // 创建测试请求
    let request = ChatRequest {
        messages: vec![
            Message {
                role: MessageRole::User,
                content: "你好，请介绍一下你的功能".to_string(),
            }
        ],
        model: None,
        temperature: Some(0.7),
        max_tokens: Some(100),
        stream: None,
    };

    // 发送聊天请求
    match provider.chat(request).await {
        Ok(response) => {
            println!("\n📝 AI 响应:");
            println!("角色: {:?}", response.message.role);
            println!("内容: {}", response.message.content);
            println!("模型: {}", response.model);

            if let Some(usage) = response.usage {
                println!("Token 使用: {} (提示) + {} (完成) = {} (总计)",
                    usage.prompt_tokens, usage.completion_tokens, usage.total_tokens);
            }
        }
        Err(e) => {
            eprintln!("❌ 错误: {}", e);
        }
    }

    println!("\n✅ 程序执行完成");
    Ok(())
}
