use serde::{Deserialize, Serialize};

use super::member_blacklist_op::MemberBlacklistOp;

/// 群黑名单操作请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_member_blacklist.post.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberBlacklistRequest {
    /// 操作类型：`del` 移出黑名单，`add` 加入黑名单
    pub op: MemberBlacklistOp,
    /// 目标成员 openid 列表，单次最多 20 个
    pub member_openids: Vec<String>,
}
