use crate::models::{ChatRequest, ChatResponse, ChatResponseBuilder, Result};
use crate::providers::AIProvider;
use async_trait::async_trait;
use async_openai::{types::{
    ChatCompletionResponseMessage,
}, config::OpenAIConfig, Client as OpenAIClient};
use futures::{stream, Stream, StreamExt};
use std::pin::Pin;

/// OpenAI Provider 实现
pub struct OpenAIProvider {
    /// OpenAI客户端
    client: OpenAIClient<OpenAIConfig>,
    /// 默认模型
    default_model: String,
}

impl OpenAIProvider {
    /// 创建新的 OpenAI Provider 实例
    pub fn new(api_key: String, base_url: Option<String>, default_model: Option<String>) -> Self {
        if default_model.is_none() {
            panic!("OpenAI Provider requires a default model")
        }
        if api_key.is_empty() {
            panic!("OpenAI Provider requires a api key")
        }

        let mut config = OpenAIConfig::new().with_api_key(api_key);
        if let Some(url) = base_url {
            if !url.is_empty() {
                config = config.with_api_base(url);
            }
        }
        let client = OpenAIClient::with_config(config);

        Self {
            client,
            default_model: default_model.unwrap_or_else(|| "gpt-3.5-turbo".to_string()),
        }
    }

    /// 创建带有预配置客户端的 OpenAI Provider 实例
    pub fn with_client(client: OpenAIClient<OpenAIConfig>, default_model: Option<String>) -> Self {
        Self {
            client,
            default_model: default_model.unwrap_or_else(|| "gpt-3.5-turbo".to_string()),
        }
    }

    /// 获取模型名称，优先使用请求中的模型，否则使用默认模型
    pub fn get_model(&self, request: &ChatRequest) -> String {
        request.model.clone().unwrap_or_else(|| self.default_model.clone())
    }
    pub fn get_default_model(&self) -> String {
        self.default_model.clone()
    }

    /// 将内部消息格式转换为OpenAI消息格式
    fn convert_to_openai_messages(&self, messages: &[crate::models::Message]) -> Vec<ChatCompletionResponseMessage> {
        todo!()
    }

    /// 将OpenAI响应转换为内部响应格式
    fn convert_from_openai_response(
        &self,
        response: async_openai::types::CreateChatCompletionResponse,
    ) -> Result<ChatResponse> {
        todo!()
    }

    /// 从OpenAI流式响应中提取内容
    async fn extract_stream_content(
        &self,
        mut stream: impl Stream<Item = Result<async_openai::types::CreateChatCompletionStreamResponse>> + Unpin,
    ) -> Pin<Box<dyn Stream<Item = Result<String>> + Send>> {
        todo!()
    }
}

#[async_trait]
impl AIProvider for OpenAIProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        let last_message = request.messages.last()
            .map(|msg| msg.content.clone())
            .unwrap_or_else(|| "没有消息".to_string());

        Ok(ChatResponseBuilder::new()
            .with_message(format!("这是对 '{}' 的模拟响应", last_message))
            .with_model(request.model.as_deref().unwrap_or("gpt-3.5-turbo"))
            .with_usage(50, 20)
            .build())
    }

    async fn stream_chat(&self, request: ChatRequest) -> Result<Pin<Box<dyn Stream<Item = Result<String>> + Send>>> {
        let last_message = request.messages.last()
            .map(|msg| msg.content.clone())
            .unwrap_or_else(|| "没有消息".to_string());

        let response = format!("这是对 '{}' 的模拟流式响应", last_message);
        let chars: Vec<char> = response.chars().collect();
        let stream = futures::stream::iter(chars.into_iter().map(|c| Ok(c.to_string())));
        Ok(Box::pin(stream))
    }
}
