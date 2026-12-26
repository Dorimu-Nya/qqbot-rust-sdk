use http::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::strategy_enable::StrategyEnable;
use super::JoinApprovalStrategyApi;

/// 入群自动审批策略
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JoinApprovalStrategy {
    /// 策略 ID
    #[serde(default)]
    pub strategy_id: Option<String>,
    /// 关联的群 OpenID 列表（创建时使用 `group_openids` 时返回）
    #[serde(default)]
    pub group_openids: Vec<String>,
    /// 关联的 QQ 群号列表（响应示例为脱敏字符串，如 `"10****499"`）
    #[serde(default)]
    pub group_ids: Vec<String>,
    /// 白名单中的号码数量（估算）
    #[serde(default)]
    pub whitelist_user_count: Option<u64>,
    /// 策略是否启用：`on`-启用，`off`-关闭
    #[serde(default)]
    pub is_enable: Option<StrategyEnable>,
    /// 过期时间（RFC3339 格式）
    #[serde(default)]
    pub expire_at: Option<String>,
    /// 创建时间（RFC3339 格式）
    #[serde(default)]
    pub created_at: Option<String>,
    /// 最近更新时间（RFC3339 格式）
    #[serde(default)]
    pub updated_at: Option<String>,
    /// 策略备注
    #[serde(default)]
    pub remark: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 查询入群自动审批策略列表响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JoinApprovalStrategiesResponse {
    /// 生效中的策略列表
    #[serde(default)]
    pub strategies: Vec<JoinApprovalStrategy>,
    /// 下一页游标，空串表示已到末页
    #[serde(default)]
    pub next_cursor: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> JoinApprovalStrategyApi<C> {
    /// 查询入群自动审批策略列表
    ///
    /// 查询当前生效中的策略列表，按创建时间倒序，支持分页。
    ///
    /// HTTP: `GET /v2/groups/join_approval_strategy`
    ///
    /// 接口频率限制: 60 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy.get.html>
    pub async fn list_strategies(
        &self,
        cursor: Option<&str>,
        limit: Option<u32>,
    ) -> Result<JoinApprovalStrategiesResponse, ApiRequestError> {
        let mut params = Vec::new();
        if let Some(cursor) = cursor {
            params.push(("cursor", cursor.to_owned()));
        }
        if let Some(limit) = limit {
            params.push(("limit", limit.to_string()));
        }

        self.client
            .request::<serde_json::Value, JoinApprovalStrategiesResponse>(
                "v2/groups/join_approval_strategy",
                Method::GET,
                if params.is_empty() {
                    None
                } else {
                    Some(&params)
                },
                None,
            )
            .await
    }
}
