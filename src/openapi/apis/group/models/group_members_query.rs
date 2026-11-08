use serde::{Deserialize, Serialize};

/// 获取群成员列表查询参数
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_members.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GroupMembersQuery {
    /// 分页游标，首次请求可不传或传空串；后续传上一次响应的 `next_cursor`
    #[serde(default)]
    pub cursor: Option<String>,
}
