use serde::{Deserialize, Serialize};

/// 输入中状态（`msg_type = 6`）
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_messages.post.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputNotify {
    /// 输入类型，固定填 `1`
    pub input_type: u8,
    /// 状态持续时间（秒），最长 60s
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_second: Option<u32>,
}
