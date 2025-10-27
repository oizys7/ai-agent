//! 测试工具模块
//! 提供通用的测试辅助功能和测试数据构建器

use ag::{ChatRequest, ChatResponse, Message, MessageRole, Usage};
use ag::models::ChatResponseBuilder;

#[cfg(test)]
mod tests {
    use ag::models::{ChatRequestBuilder, ChatResponseBuilder};

    #[test]
    fn test_chat_request_builder() {
        let request = ChatRequestBuilder::new()
            .with_system_message("你是一个助手")
            .with_user_message("你好")
            .with_model("gpt-4")
            .with_temperature(0.7)
            .build();

        assert_eq!(request.messages.len(), 2);
        assert_eq!(request.model, Some("gpt-4".to_string()));
        assert_eq!(request.temperature, Some(0.7));
    }

    #[test]
    fn test_chat_response_builder() {
        let response = ChatResponseBuilder::new()
            .with_message("你好！有什么可以帮助你的吗？")
            .with_model("gpt-4")
            .with_usage(50, 20)
            .build();

        assert_eq!(response.message.content, "你好！有什么可以帮助你的吗？");
        assert_eq!(response.model, "gpt-4");
        assert!(response.usage.is_some());
        let usage = response.usage.unwrap();
        assert_eq!(usage.prompt_tokens, 50);
        assert_eq!(usage.completion_tokens, 20);
        assert_eq!(usage.total_tokens, 70);
    }
}