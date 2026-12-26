use http::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::strategy_enable::StrategyEnable;
use super::JoinApprovalStrategyApi;

/// 创建入群自动审批策略请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateJoinApprovalStrategyRequest {
    /// 关联的群 OpenID 列表，最多 100 个；与 `group_ids` 互斥且二选一必填
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_openids: Option<Vec<String>>,
    /// 关联的 QQ 群号列表，最多 100 个；与 `group_openids` 互斥且二选一必填
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_ids: Option<Vec<u64>>,
    /// 是否启用策略：`on`-启用，`off`-关闭，默认 `on`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_enable: Option<StrategyEnable>,
    /// 过期时间（RFC3339 格式）；不传默认一年过期
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expire_at: Option<String>,
    /// 策略备注，最多 255 个汉字
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
}

/// 创建入群自动审批策略响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateJoinApprovalStrategyResponse {
    /// 服务端生成的策略 ID
    #[serde(default)]
    pub strategy_id: Option<String>,
    /// 是否启用：`on`-启用，`off`-关闭
    #[serde(default)]
    pub is_enable: Option<StrategyEnable>,
    /// 过期时间（RFC3339 格式）
    #[serde(default)]
    pub expire_at: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> JoinApprovalStrategyApi<C> {
    /// 创建入群自动审批策略
    ///
    /// 创建入群自动审批策略，指定关联群。一个机器人最多 20 个策略。
    ///
    /// HTTP: `POST /v2/groups/join_approval_strategy`
    ///
    /// 接口频率限制: 60 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy.post.html>
    pub async fn create_strategy(
        &self,
        body: &CreateJoinApprovalStrategyRequest,
    ) -> Result<CreateJoinApprovalStrategyResponse, ApiRequestError> {
        self.client
            .request(
                "v2/groups/join_approval_strategy",
                Method::POST,
                None,
                Some(body),
            )
            .await
    }
}
