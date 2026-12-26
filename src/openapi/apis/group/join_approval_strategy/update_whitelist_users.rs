use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::JoinApprovalStrategyApi;

/// 白名单号码操作类型
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id_whitelist_users.post.html>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WhitelistUsersOp {
    /// 新增号码
    Add,
    /// 删除号码
    Del,
}

/// 修改入群自动审批策略白名单号码请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id_whitelist_users.post.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateWhitelistUsersRequest {
    /// 操作类型：`add` 新增号码，`del` 删除号码
    pub op: WhitelistUsersOp,
    /// QQ 号码列表，单次最多 10000 个（字符串类型避免 JS 精度问题）
    pub whitelist_users: Vec<String>,
}

/// 修改入群自动审批策略白名单号码响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id_whitelist_users.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateWhitelistUsersResponse {
    /// 策略 ID
    #[serde(default)]
    pub strategy_id: Option<String>,
    /// 操作后策略当前白名单号码数（估算）
    #[serde(default)]
    pub whitelist_user_count: Option<u64>,
    /// 策略更新时间（RFC3339 格式）
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> JoinApprovalStrategyApi<C> {
    /// 修改入群自动审批策略的白名单号码
    ///
    /// 对指定策略批量新增或删除白名单 QQ 号码，单次最多 10000 个，号码上限 10W。
    ///
    /// HTTP: `POST /v2/groups/join_approval_strategy/{strategy_id}/whitelist_users`
    ///
    /// 接口频率限制: 60 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id_whitelist_users.post.html>
    pub async fn update_whitelist_users(
        &self,
        strategy_id: &str,
        body: &UpdateWhitelistUsersRequest,
    ) -> Result<UpdateWhitelistUsersResponse, ApiRequestError> {
        let strategy_id = utf8_percent_encode(strategy_id, NON_ALPHANUMERIC);
        let path = format!("v2/groups/join_approval_strategy/{strategy_id}/whitelist_users");

        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
