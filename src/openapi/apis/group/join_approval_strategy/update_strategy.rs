use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::strategy_enable::StrategyEnable;
use super::JoinApprovalStrategyApi;

/// 关联群增删操作类型
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id.patch.html>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StrategyGroupActionOp {
    /// 新增关联群
    Add,
    /// 删除关联群
    Del,
}

/// 关联群增删操作
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id.patch.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyGroupAction {
    /// 操作类型：`add` 新增关联群，`del` 删除关联群
    pub op: StrategyGroupActionOp,
    /// 待操作的群 OpenID 列表；与 `group_ids` 互斥
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_openids: Option<Vec<String>>,
    /// 待操作的 QQ 群号列表；与 `group_openids` 互斥
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_ids: Option<Vec<u64>>,
}

/// 修改入群自动审批策略请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id.patch.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateJoinApprovalStrategyRequest {
    /// 是否启用策略：`on`-启用，`off`-关闭
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_enable: Option<StrategyEnable>,
    /// 过期时间（RFC3339 格式）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expire_at: Option<String>,
    /// 关联群增删操作；群标识形式须与创建时一致
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_action: Option<StrategyGroupAction>,
    /// 策略备注，最多 255 个汉字
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
}

/// 修改入群自动审批策略响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id.patch.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateJoinApprovalStrategyResponse {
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
    /// 修改入群自动审批策略
    ///
    /// 修改策略的生效状态、失效时间或增删关联群。
    ///
    /// HTTP: `PATCH /v2/groups/join_approval_strategy/{strategy_id}`
    ///
    /// 接口频率限制: 60 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id.patch.html>
    pub async fn update_strategy(
        &self,
        strategy_id: &str,
        body: &UpdateJoinApprovalStrategyRequest,
    ) -> Result<UpdateJoinApprovalStrategyResponse, ApiRequestError> {
        let strategy_id = utf8_percent_encode(strategy_id, NON_ALPHANUMERIC);
        let path = format!("v2/groups/join_approval_strategy/{strategy_id}");

        self.client
            .request(&path, Method::PATCH, None, Some(body))
            .await
    }
}
