use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// 群成员信息
///
/// 参考1: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_members.get.html>
///
/// 参考2: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_members_member_openid.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GroupMember {
    /// 成员 OpenID
    #[serde(default)]
    pub member_openid: Option<String>,
    /// 用户昵称
    #[serde(default)]
    pub username: Option<String>,
    /// 群成员角色。`member`-普通成员，`owner`-群主，`admin`-管理员
    #[serde(default)]
    pub member_role: Option<String>,
    /// 是否机器人
    #[serde(default)]
    pub bot: Option<bool>,
    /// 入群时间戳（RFC3339 格式）
    #[serde(default)]
    pub joined_at: Option<String>,
    /// 用户在应用/开放平台下的统一标识（如有）
    #[serde(default)]
    pub union_openid: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
