use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::GroupApis;

/// 入群申请审批动作
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_approval_join_request_member_openid.post.html>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JoinRequestApprovalOp {
    /// 通过
    Approve,
    /// 拒绝
    Decline,
}

/// 入群申请审批请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_approval_join_request_member_openid.post.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApproveJoinRequestBody {
    /// 审批动作：`approve` 通过，`decline` 拒绝
    pub op: JoinRequestApprovalOp,
    /// 申请 ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_request_id: Option<String>,
    /// 拒绝理由，`op=decline` 时可填
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reject_reason: Option<String>,
    /// 是否同时加入群黑名单，默认 false，`op=decline` 时可填
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_to_member_blacklist: Option<bool>,
}

impl<C: HttpClient> GroupApis<C> {
    /// 入群申请审批
    ///
    /// 审批入群申请：`approve` 通过，`decline` 拒绝。机器人需拥有群管理员身份。
    ///
    /// HTTP: `POST /v2/groups/{group_openid}/approval_join_request/{member_openid}`
    ///
    /// 接口频率限制: 60 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_approval_join_request_member_openid.post.html>
    pub async fn approve_join_request(
        &self,
        group_openid: &str,
        member_openid: &str,
        body: &ApproveJoinRequestBody,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let member_openid = utf8_percent_encode(member_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/approval_join_request/{member_openid}");

        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
