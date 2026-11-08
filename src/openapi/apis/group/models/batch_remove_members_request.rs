use serde::{Deserialize, Serialize};

/// 群成员批量移除请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_batch_remove_members.post.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchRemoveMembersRequest {
    /// 需要移除的成员 `member_openid` 列表，单次最多 20 个
    pub member_openids: Vec<String>,
    /// 是否同时加入群黑名单，默认 `false`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_to_member_blacklist: Option<bool>,
}
