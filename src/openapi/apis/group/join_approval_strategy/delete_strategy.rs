use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::JoinApprovalStrategyApi;

impl<C: HttpClient> JoinApprovalStrategyApi<C> {
    /// 删除入群自动审批策略
    ///
    /// 删除指定的入群自动审批策略。
    ///
    /// HTTP: `DELETE /v2/groups/join_approval_strategy/{strategy_id}`
    ///
    /// 接口频率限制: 60 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id.delete.html>
    pub async fn delete_strategy(
        &self,
        strategy_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let strategy_id = utf8_percent_encode(strategy_id, NON_ALPHANUMERIC);
        let path = format!("v2/groups/join_approval_strategy/{strategy_id}");

        self.client
            .request::<serde_json::Value, serde_json::Value>(&path, Method::DELETE, None, None)
            .await
    }
}
