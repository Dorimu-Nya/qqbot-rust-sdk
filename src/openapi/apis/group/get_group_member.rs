use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::api_request::{ApiRequestError, ApiRequestExt};
use super::super::super::models::err_resp::ErrResp;
use super::GroupApis;

impl GroupApis {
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
    ) -> Result<super::models::group_member::GroupMember, ApiRequestError<ErrResp>> {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let member_openid = utf8_percent_encode(member_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/members/{member_openid}");

        self.request
            .request::<serde_json::Value, super::models::group_member::GroupMember, ErrResp>(
                &path,
                Method::GET,
                None,
                None,
            )
            .await
    }
}
