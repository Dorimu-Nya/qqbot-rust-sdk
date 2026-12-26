use serde::{Deserialize, Serialize};

use super::input_notify::InputNotify;
use super::json_object::JsonObject;
use super::keyboard::Keyboard;
use super::message_ark::MessageArk;
use super::message_card::MessageCard;
use super::message_embed::MessageEmbed;
use super::message_markdown::MessageMarkdown;
use super::message_media::MessageMedia;
use super::message_type::MessageType;
use super::suggest_prompt::SuggestPrompt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMessageRequest {
    #[serde(default)]
    pub content: Option<String>,
    pub msg_type: MessageType,
    #[serde(default)]
    pub markdown: Option<MessageMarkdown>,
    #[serde(default)]
    pub keyboard: Option<Keyboard>,
    #[serde(default)]
    pub ark: Option<MessageArk>,
    #[serde(default)]
    pub media: Option<MessageMedia>,
    #[serde(default)]
    pub embed: Option<MessageEmbed>,
    #[serde(default)]
    pub message_reference: Option<JsonObject>,
    #[serde(default)]
    pub event_id: Option<String>,
    #[serde(default)]
    pub msg_id: Option<String>,
    #[serde(default)]
    pub msg_seq: Option<u64>,
    /// 指明发送消息为互动召回消息，与 `msg_id`、`event_id` 互斥使用
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_wakeup: Option<bool>,
    /// 图文卡片消息，`msg_type = 8` 时填写
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<MessageCard>,
    /// 输入中状态，`msg_type = 6` 时使用
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_notify: Option<InputNotify>,
    /// 自动建议列表（单聊文本、Markdown 消息支持，最多 3 条）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggest_prompt: Option<Vec<SuggestPrompt>>,
}
