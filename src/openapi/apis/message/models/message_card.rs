use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// 图文卡片消息（`msg_type = 8`）
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_messages.post.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageCard {
    /// 卡片类型：`tuwen` 图文卡片
    #[serde(rename = "type")]
    pub card_type: String,
    /// 卡片内容对象
    pub content: Value,
}

impl MessageCard {
    /// 构造图文卡片消息（`type = "tuwen"`）
    pub fn tuwen(
        title: impl Into<String>,
        description: impl Into<String>,
        url: impl Into<String>,
        pic_url: impl Into<String>,
    ) -> Self {
        Self {
            card_type: "tuwen".to_owned(),
            content: json!({
                "title": title.into(),
                "description": description.into(),
                "url": url.into(),
                "pic_url": pic_url.into(),
            }),
        }
    }
}
