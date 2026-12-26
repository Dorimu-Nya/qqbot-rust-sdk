use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// 发送消息响应扩展信息
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_messages.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MessageExtInfo {
    /// 引用消息索引，对应消息事件 `ext` 里的 `msg_idx` 与 `ref_msg_idx`
    #[serde(default)]
    pub ref_idx: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
