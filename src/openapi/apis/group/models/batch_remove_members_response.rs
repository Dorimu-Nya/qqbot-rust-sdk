use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// 群成员批量移除响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_batch_remove_members.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatchRemoveMembersResponse {
    /// 成功时返回 `success`
    #[serde(default)]
    pub remove_members_result: Option<String>,
    /// 拉黑失败的 openid
    #[serde(default)]
    pub add_to_member_blacklist_fail_openids: Vec<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
