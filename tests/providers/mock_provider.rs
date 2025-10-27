//! Mock AI Provider实现
//! 用于测试中的AI供应商模拟

use ag::models::{ChatRequest, ChatResponseBuilder, ChatResponse, Result};
use ag::providers::AIProvider;
use async_trait::async_trait;
use futures::{stream, Stream};
use mockall::mock;
use std::pin::Pin;

/// Mock AI Provider，使用mockall库自动生成
mock! {
    pub AIProvider {}

    #[async_trait::async_trait]
    impl AIProvider for AIProvider {
        async fn chat(&self, request: ChatRequest) -> Result<ChatResponse>;
        async fn stream_chat(&self, request: ChatRequest) -> Result<Pin<Box<dyn Stream<Item = Result<String>> + Send>>>;
    }
}

/// 预定义的Mock响应生成器
pub struct MockResponseGenerator;

impl MockResponseGenerator {
    /// 创建标准的模拟聊天响应
    pub fn create_mock_chat_response(request: &ChatRequest) -> ChatResponse {
        let last_message = request.messages.last()
            .map(|msg| msg.content.clone())
            .unwrap_or_else(|| "没有消息".to_string());

        ChatResponseBuilder::new()
            .with_message(format!("这是对 '{}' 的模拟响应", last_message))
            .with_model(request.model.as_deref().unwrap_or("gpt-3.5-turbo"))
            .with_usage(50, 20)
            .build()
    }

    /// 创建流式响应的内容
    pub fn create_stream_content(request: &ChatRequest) -> String {
        let last_message = request.messages.last()
            .map(|msg| msg.content.clone())
            .unwrap_or_else(|| "没有消息".to_string());

        format!("这是对 '{}' 的模拟流式响应", last_message)
    }

    /// 将字符串转换为字符流
    pub fn string_to_stream(content: String) -> Pin<Box<dyn Stream<Item = Result<String>> + Send>> {
        let chars: Vec<char> = content.chars().collect();
        let stream = stream::iter(chars.into_iter().map(|c| Ok(c.to_string())));
        Box::pin(stream)
    }

    /// 创建错误的响应
    pub fn create_error_response(message: &str) -> Result<ChatResponse> {
        Err(ag::models::Error::Api {
            message: message.to_string(),
            code: Some("mock_error".to_string()),
        })
    }

    /// 创建错误流
    pub fn create_error_stream(message: String) -> Pin<Box<dyn Stream<Item = Result<String>> + Send>> {
        let error = ag::models::Error::Api {
            message,
            code: Some("mock_error".to_string()),
        };
        Box::pin(stream::once(async { Err(error) }))
    }
}

#[cfg(test)]
mod tests {
    use futures::StreamExt;
    use ag::models::ChatRequestBuilder;
    use super::*;

    #[tokio::test]
    async fn test_mock_response_generator() {
        let request = ChatRequestBuilder::new()
            .with_user_message("测试消息")
            .with_model("gpt-4")
            .build();

        let response = MockResponseGenerator::create_mock_chat_response(&request);

        assert_eq!(response.model, "gpt-4");
        assert!(response.message.content.contains("测试消息"));
        assert!(response.usage.is_some());
    }

    #[tokio::test]
    async fn test_stream_content_creation() {
        let request = ChatRequestBuilder::new()
            .with_user_message("流式测试")
            .build();

        let content = MockResponseGenerator::create_stream_content(&request);

        assert!(content.contains("流式测试"));
        assert!(content.contains("模拟流式响应"));
    }

    #[tokio::test]
    async fn test_string_to_stream() {
        let content = "测试流式内容".to_string();
        let mut stream = MockResponseGenerator::string_to_stream(content.clone());

        let mut collected = String::new();
        while let Some(chunk) = stream.next().await {
            collected.push_str(&chunk.unwrap());
        }

        assert_eq!(collected, content);
    }

    #[tokio::test]
    async fn test_error_response() {
        let error_result = MockResponseGenerator::create_error_response("测试错误");

        assert!(error_result.is_err());
        let error = error_result.unwrap_err();
        match error {
            ag::models::Error::Api { message, code } => {
                assert_eq!(message, "测试错误");
                assert_eq!(code, Some("mock_error".to_string()));
            }
            _ => panic!("预期的错误类型不匹配"),
        }
    }
}