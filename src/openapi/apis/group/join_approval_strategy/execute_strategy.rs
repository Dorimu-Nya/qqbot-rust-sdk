use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::JoinApprovalStrategyApi;

impl<C: HttpClient> JoinApprovalStrategyApi<C> {
    /// 执行入群自动审批策略
    ///
    /// 对策略关联的全部群发起全量扫描，命中白名单号码的入群申请自动审批通过。异步执行。
    ///
    /// HTTP: `POST /v2/groups/join_approval_strategy/{strategy_id}/execute`
    ///
    /// 接口频率限制: 60 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy_strategy_id_execute.post.html>
    pub async fn execute_strategy(
        &self,
        strategy_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let strategy_id = utf8_percent_encode(strategy_id, NON_ALPHANUMERIC);
        let path = format!("v2/groups/join_approval_strategy/{strategy_id}/execute");
        let empty_body = serde_json::json!({});

        self.client
            .request::<serde_json::Value, serde_json::Value>(
                &path,
                Method::POST,
                None,
                Some(&empty_body),
            )
            .await
    }
}
