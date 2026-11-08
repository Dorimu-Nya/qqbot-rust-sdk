use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::api_request::{ApiRequestError, ApiRequestExt};
use super::super::super::models::err_resp::ErrResp;
use super::GroupApis;

impl GroupApis {
    /// 群黑名单查询
    ///
    /// 查询群黑名单列表，支持分页。
    ///
    /// HTTP: `GET /v2/groups/{group_openid}/member_blacklist`
    ///
    /// 接口频率限制: 30 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_member_blacklist.get.html>
    pub async fn get_member_blacklist(
        &self,
        group_openid: &str,
        query: Option<&super::models::member_blacklist_query::MemberBlacklistQuery>,
    ) -> Result<
        super::models::member_blacklist_response::MemberBlacklistResponse,
        ApiRequestError<ErrResp>,
    > {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/member_blacklist");
        let mut params = Vec::new();
        if let Some(query) = query {
            if let Some(cursor) = &query.cursor {
                params.push(("cursor", cursor.clone()));
            }
            if let Some(limit) = query.limit {
                params.push(("limit", limit.to_string()));
            }
        }

        self.request
            .request::<
                serde_json::Value,
                super::models::member_blacklist_response::MemberBlacklistResponse,
                ErrResp,
            >(
                &path,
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
