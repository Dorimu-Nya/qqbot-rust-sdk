use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::api_request::{ApiRequestError, ApiRequestExt};
use super::super::super::models::err_resp::ErrResp;
use super::GroupApis;

impl GroupApis {
    /// 群成员批量移除
    ///
    /// 批量移除群成员，单次最多 20 个，可选择同时加入黑名单。
    ///
    /// HTTP: `POST /v2/groups/{group_openid}/batch_remove_members`
    ///
    /// 接口频率限制: 30 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_batch_remove_members.post.html>
    pub async fn batch_remove_members(
        &self,
        group_openid: &str,
        body: &super::models::batch_remove_members_request::BatchRemoveMembersRequest,
    ) -> Result<
        super::models::batch_remove_members_response::BatchRemoveMembersResponse,
        ApiRequestError<ErrResp>,
    > {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/batch_remove_members");

        self.request
            .request::<
                _,
                super::models::batch_remove_members_response::BatchRemoveMembersResponse,
                ErrResp,
            >(&path, Method::POST, None, Some(body))
            .await
    }
}
