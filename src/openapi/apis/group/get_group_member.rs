use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::GroupApis;

impl<C: HttpClient> GroupApis<C> {
    /// 获取群成员信息
    ///
    /// 获取指定群成员的详细信息。
    ///
    /// HTTP: `GET /v2/groups/{group_openid}/members/{member_openid}`
    ///
    /// 接口频率限制: 30 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_members_member_openid.get.html>
    pub async fn get_group_member(
        &self,
        group_openid: &str,
        member_openid: &str,
    ) -> Result<super::models::group_member::GroupMember, ApiRequestError> {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let member_openid = utf8_percent_encode(member_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/members/{member_openid}");

        self.client
            .request::<serde_json::Value, super::models::group_member::GroupMember>(
                &path,
                Method::GET,
                None,
                None,
            )
            .await
    }
}
