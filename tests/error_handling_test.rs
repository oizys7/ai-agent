//! 错误处理测试
//! 测试各种错误场景和错误处理机制

use ag::models::{ChatRequest, Error, ChatRequestBuilder};
use ag::providers::{openai::OpenAIProvider, AIProvider};
use futures::StreamExt;


#[tokio::test]
async fn test_api_error_handling() {
    // 使用无效的API密钥
    let provider = OpenAIProvider::new(
        "invalid-key".to_string(),
        None,
        Some("gpt-3.5-turbo".to_string()),
    );

    let request = ChatRequestBuilder::new()
        .with_user_message("测试API错误")
        .build();

    match provider.chat(request).await {
        Ok(_) => panic!("预期的错误，但收到了成功响应"),
        Err(e) => {
            match e {
                Error::Api { message, code } => {
                    assert!(!message.is_empty());
                    assert!(message.contains("401") || message.contains("unauthorized") || message.contains("auth"));
                    // 某些错误可能没有code
                }
                _ => panic!("预期的API错误，但得到: {:?}", e),
            }
        }
    }
}

#[tokio::test]
async fn test_network_error_handling() {
    // 使用无效的基础URL来模拟网络错误
    let provider = OpenAIProvider::new(
        "test-key".to_string(),
        Some("https://invalid-domain-that-does-not-exist-12345.com".to_string()),
        Some("gpt-3.5-turbo".to_string()),
    );

    let request = ChatRequestBuilder::new()
        .with_user_message("测试网络错误")
        .build();

    match provider.chat(request).await {
        Ok(_) => panic!("预期的网络错误，但收到了成功响应"),
        Err(e) => {
            match e {
                Error::Network(_) => {
                    // 网络错误是预期的
                }
                Error::Api { message, .. } => {
                    // 也可能被包装为API错误
                    assert!(message.contains("error") || message.contains("connect") || message.contains("resolve"));
                }
                _ => panic!("预期的网络错误，但得到: {:?}", e),
            }
        }
    }
}

#[tokio::test]
async fn test_empty_message_error() {
    let provider = OpenAIProvider::new(
        "test-key".to_string(),
        None,
        Some("gpt-3.5-turbo".to_string()),
    );

    // 创建没有消息的请求
    let request = ChatRequestBuilder::new().build();

    match provider.chat(request).await {
        Ok(_) => panic!("预期的错误，但收到了成功响应"),
        Err(e) => {
            match e {
                Error::Api { message, .. } => {
                    // OpenAI API通常会返回关于空消息的错误
                    assert!(message.contains("messages") || message.contains("invalid") || message.contains("empty"));
                }
                _ => panic!("预期的API错误，但得到: {:?}", e),
            }
        }
    }
}

#[tokio::test]
async fn test_large_message_error() {
    let provider = OpenAIProvider::new(
        "test-key".to_string(),
        None,
        Some("gpt-3.5-turbo".to_string()),
    );

    // 创建一个超长的消息（超过token限制）
    let long_message = "这是一个很长的消息。".repeat(10000);
    let request = ChatRequestBuilder::new()
        .with_user_message(long_message)
        .with_max_tokens(1) // 强制错误
        .build();

    match provider.chat(request).await {
        Ok(_) => panic!("预期的错误，但收到了成功响应"),
        Err(e) => {
            match e {
                Error::Api { message, .. } => {
                    assert!(message.contains("token") || message.contains("too large") || message.contains("maximum"));
                }
                _ => panic!("预期的API错误，但得到: {:?}", e),
            }
        }
    }
}

#[tokio::test]
async fn test_stream_error_handling() {
    let provider = OpenAIProvider::new(
        "invalid-key".to_string(),
        None,
        Some("gpt-3.5-turbo".to_string()),
    );

    let request = ChatRequestBuilder::new()
        .with_user_message("测试流式错误")
        .build();

    match provider.stream_chat(request).await {
        Ok(mut stream) => {
            // 即使stream创建成功，后续读取可能会出错
            match stream.next().await {
                Some(Err(e)) => {
                    match e {
                        Error::Api { message, .. } => {
                            assert!(!message.is_empty());
                        }
                        _ => panic!("预期的流式API错误，但得到: {:?}", e),
                    }
                }
                Some(Ok(_)) => panic!("预期的流式错误，但收到了成功响应"),
                None => panic!("预期的错误，但流正常结束"),
            }
        }
        Err(e) => {
            // 流创建本身可能就失败
            match e {
                Error::Api { message, .. } => {
                    assert!(!message.is_empty());
                }
                _ => panic!("预期的API错误，但得到: {:?}", e),
            }
        }
    }
}

#[tokio::test]
async fn test_serialization_error() {
    let provider = OpenAIProvider::new(
        "test-key".to_string(),
        None,
        Some("gpt-3.5-turbo".to_string()),
    );

    // 测试使用可能导致序列化问题的消息
    let request = ChatRequest {
        messages: vec![],
        model: None,
        temperature: Some(f32::NAN), // NaN值可能导致序列化问题
        max_tokens: None,
        stream: None,
    };

    match provider.chat(request).await {
        Ok(_) => panic!("预期的序列化错误，但收到了成功响应"),
        Err(e) => {
            // 可能是序列化错误或API错误
            match e {
                Error::Serialization(_) => {
                    // 序列化错误是预期的
                }
                Error::Api { message, .. } => {
                    // 也可能被包装为API错误
                    assert!(!message.is_empty());
                }
                _ => panic!("预期的序列化或API错误，但得到: {:?}", e),
            }
        }
    }
}

#[test]
fn test_error_message_formatting() {
    // 测试不同类型错误的格式化
    let api_error = Error::Api {
        message: "API调用失败".to_string(),
        code: Some("api_error".to_string()),
    };

    let config_error = Error::Config("配置文件格式错误".to_string());

    // 使用一个简单的序列化错误
    let serialization_error = Error::Serialization(
        serde_json::from_str::<serde_json::Value>("invalid json").unwrap_err()
    );

    // 验证错误消息可以正确格式化
    assert!(api_error.to_string().contains("API调用失败"));
    assert!(config_error.to_string().contains("配置错误"));
    assert!(serialization_error.to_string().contains("序列化错误"));
}

#[tokio::test]
async fn test_error_recovery_mechanisms() {
    let provider = OpenAIProvider::new(
        "test-key".to_string(),
        None,
        Some("gpt-3.5-turbo".to_string()),
    );

    // 测试连续的错误请求
    let failed_request = ChatRequestBuilder::new()
        .with_user_message("")
        .build();

    // 发送多个连续的失败请求
    for _ in 0..3 {
        match provider.chat(failed_request.clone()).await {
            Ok(_) => panic!("预期的错误，但收到了成功响应"),
            Err(_) => {
                // 错误是预期的，继续下一次测试
            }
        }
    }

    // 在正常情况下，provider应该能够恢复并处理后续请求
    let valid_request = ChatRequestBuilder::new()
        .with_user_message("正常请求")
        .build();

    // 这里我们只验证provider不会崩溃，即使请求失败
    let _ = provider.chat(valid_request).await;
}

#[tokio::test]
async fn test_timeout_handling() {
    // 使用一个很可能超时的URL
    let provider = OpenAIProvider::new(
        "test-key".to_string(),
        Some("https://httpbin.org/delay/30".to_string()), // 30秒延迟，但我们的超时应该更短
        Some("gpt-3.5-turbo".to_string()),
    );

    let request = ChatRequestBuilder::new()
        .with_user_message("测试超时")
        .build();

    // 这个测试可能需要很长时间，所以我们在实际CI/CD中可能需要mock
    // 但这里我们展示如何测试超时场景
    match provider.chat(request).await {
        Ok(_) => panic!("预期的超时错误，但收到了成功响应"),
        Err(e) => {
            match e {
                Error::Network(network_err) => {
                    // 网络错误可能包含超时信息
                    let error_str = network_err.to_string();
                    assert!(error_str.contains("timeout") || error_str.contains("deadline") || error_str.contains("connection"));
                }
                Error::Api { message, .. } => {
                    // 也可能被包装为API错误
                    assert!(!message.is_empty());
                }
                _ => panic!("预期的超时错误，但得到: {:?}", e),
            }
        }
    }
}