use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::group_member::GroupMember;

/// 获取群成员列表响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_members.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GroupMembersResponse {
    /// 成员列表，每次最多返回 30 条
    #[serde(default)]
    pub members: Vec<GroupMember>,
    /// 下一页游标，空串表示已到末页
    #[serde(default)]
    pub next_cursor: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
