use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// 群黑名单操作响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_member_blacklist.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemberBlacklistOperateResponse {
    /// `op=add` 时返回拉黑失败的 openid 列表；`op=del` 时同义
    #[serde(default)]
    pub fail_openids: Vec<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
