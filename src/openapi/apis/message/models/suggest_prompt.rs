use serde::{Deserialize, Serialize};

/// 自动建议项
///
/// 单条消息最多 3 个自动建议，每条建议最多 20 个汉字，不能为空。
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_messages.post.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestPrompt {
    /// 建议文本，点击后直接作为用户消息发送
    pub text: String,
}
