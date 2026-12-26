use serde::{Deserialize, Serialize};

use super::keyboard::Keyboard;
use super::message_markdown_param::MessageMarkdownParam;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMarkdown {
    pub content: Option<String>,
    pub custom_template_id: Option<String>,
    pub params: Option<Vec<MessageMarkdownParam>>,
    /// 是否校验图片转存结果；为 `true` 时图片转存失败将中断发送并返回错误，默认 `false`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force_verify_image_resource: Option<bool>,
    #[serde(skip)]
    pub keyboard: Option<Keyboard>,
}
