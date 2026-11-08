use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::member_blacklist_user::MemberBlacklistUser;

/// 群黑名单查询响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_member_blacklist.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemberBlacklistResponse {
    /// 黑名单用户列表
    #[serde(default)]
    pub users: Vec<MemberBlacklistUser>,
    /// 下一页游标，空串表示已到末页
    #[serde(default)]
    pub next_cursor: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
