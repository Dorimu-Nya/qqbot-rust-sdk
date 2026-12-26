use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::GroupApis;

impl<C: HttpClient> GroupApis<C> {
    /// 获取群成员列表
    ///
    /// 每次最多返回 30 条，支持分页。
    ///
    /// HTTP: `GET /v2/groups/{group_openid}/members`
    ///
    /// 接口频率限制: 60 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_members.get.html>
    pub async fn get_group_members(
        &self,
        group_openid: &str,
        query: Option<&super::models::group_members_query::GroupMembersQuery>,
    ) -> Result<super::models::group_members_response::GroupMembersResponse, ApiRequestError>
    {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/members");
        let mut params = Vec::new();
        if let Some(query) = query {
            if let Some(cursor) = &query.cursor {
                params.push(("cursor", cursor.clone()));
            }
        }

        self.client
            .request::<
                serde_json::Value,
                super::models::group_members_response::GroupMembersResponse,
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
