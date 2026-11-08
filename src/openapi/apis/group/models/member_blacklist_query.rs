use serde::{Deserialize, Serialize};

/// 群黑名单查询参数
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_member_blacklist.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemberBlacklistQuery {
    /// 分页游标，首次请求可不传或传空串
    #[serde(default)]
    pub cursor: Option<String>,
    /// 单页数量，默认 20，最大 100
    #[serde(default)]
    pub limit: Option<u32>,
}
