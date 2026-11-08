use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// 群黑名单用户
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_member_blacklist.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemberBlacklistUser {
    /// 用户在应用/开放平台下的统一标识（如有）
    #[serde(default)]
    pub union_openid: Option<String>,
    /// 用户 openid
    #[serde(default)]
    pub member_openid: Option<String>,
    /// 用户昵称
    #[serde(default)]
    pub username: Option<String>,
    /// 拉黑时间戳（RFC3339 格式）
    #[serde(default)]
    pub banned_at: Option<String>,
    /// 是否为机器人账号
    #[serde(default)]
    pub bot: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
