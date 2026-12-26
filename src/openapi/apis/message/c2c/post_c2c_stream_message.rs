use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use serde_repr::{Deserialize_repr, Serialize_repr};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::super::models::message_ext_info::MessageExtInfo;
use super::super::models::suggest_prompt::SuggestPrompt;
use super::C2cApi;

/// 流式消息输入模式
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_stream_messages.post.html>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StreamInputMode {
    /// 追加到待下发内容（默认）
    Append,
    /// 全量替换（须以上游已下发前缀开头）
    Replace,
}

/// 流式消息输入状态
///
/// 注意：如果需要发送自动建议，发送完正文后不能发送状态 `Done (10)`，而应发送 `Completed (20)`。
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_stream_messages.post.html>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum StreamInputState {
    /// 生成中
    Generating = 1,
    /// 生成结束
    Done = 10,
    /// 自动建议生成中
    SuggestPromptGenerating = 11,
    /// 消息发送完成
    Completed = 20,
}

/// 流式消息内容格式类型
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_stream_messages.post.html>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StreamContentType {
    /// 文本消息
    Text,
    /// Markdown 消息
    Markdown,
}

/// 流式发送单聊消息请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_stream_messages.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PostC2cStreamMessageRequest {
    /// 输入模式：`append`（默认）或 `replace`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_mode: Option<StreamInputMode>,
    /// 输入状态：`1`=生成中，`10`=生成结束，`11`=自动建议生成中，`20`=消息发送完成
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_state: Option<StreamInputState>,
    /// 分片序号，从 0 递增
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
    /// 内容格式类型：`text` 或 `markdown`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<StreamContentType>,
    /// 文本或 Markdown 格式的正文内容
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_raw: Option<String>,
    /// 被动回复事件 ID（与 `msg_id` 二选一）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    /// 被动回复消息 ID（与 `event_id` 二选一）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub msg_id: Option<String>,
    /// 流式消息 ID；第一片由服务端生成并返回，后续分片需携带上一分片返回的 ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream_msg_id: Option<String>,
    /// 消息序号，用于去重
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub msg_seq: Option<u64>,
    /// 是否为召回消息；`true` 时不校验 `msg_id` / `event_id` 有效期
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_wakeup: Option<bool>,
    /// 自动建议列表（最多 3 条，仅在 `input_state = 20` 的消息中携带）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggest_prompt: Option<Vec<SuggestPrompt>>,
}

/// 流式发送单聊消息响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_stream_messages.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PostC2cStreamMessageResponse {
    /// 消息 ID（首条返回 `stream_msg_id`，用于后续分片）
    #[serde(default)]
    pub id: Option<String>,
    /// 消息发送时间（RFC3339 格式）
    #[serde(default)]
    pub timestamp: Option<String>,
    /// 扩展信息（含 `ref_idx` 引用消息索引）
    #[serde(default)]
    pub ext_info: Option<MessageExtInfo>,
    /// 流式消息剩余长度（字符数）
    #[serde(default)]
    pub remain_msg_len: Option<u64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> C2cApi<C> {
    /// 流式发送单聊消息
    ///
    /// 流式分批发送单聊消息，每个分片使用相同的 `stream_msg_id`，`index` 从 0 递增。
    ///
    /// HTTP: `POST /v2/users/{user_openid}/stream_messages`
    ///
    /// 接口频率限制: 50 QPS
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_stream_messages.post.html>
    pub async fn post_c2c_stream_message(
        &self,
        openid: &str,
        body: &PostC2cStreamMessageRequest,
    ) -> Result<PostC2cStreamMessageResponse, ApiRequestError> {
        let openid = utf8_percent_encode(openid, NON_ALPHANUMERIC);
        let path = format!("v2/users/{openid}/stream_messages");

        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
