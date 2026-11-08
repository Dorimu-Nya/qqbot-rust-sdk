use serde::{Deserialize, Serialize};

/// 群黑名单操作类型
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_member_blacklist.post.html>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MemberBlacklistOp {
    /// 加入黑名单（目标成员在群中时无法加入黑名单）
    Add,
    /// 移出黑名单
    Del,
}
