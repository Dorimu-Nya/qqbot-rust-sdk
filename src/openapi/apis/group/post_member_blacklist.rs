use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::api_request::{ApiRequestError, ApiRequestExt};
use super::super::super::models::err_resp::ErrResp;
use super::GroupApis;

impl GroupApis {
    /// 群黑名单操作
    ///
    /// 只有在目标用户不在群中时才能加入群黑名单。
    ///
    /// HTTP: `POST /v2/groups/{group_openid}/member_blacklist`
    ///
    /// 接口频率限制: 60 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_member_blacklist.post.html>
    pub async fn post_member_blacklist(
        &self,
        group_openid: &str,
        body: &super::models::member_blacklist_request::MemberBlacklistRequest,
    ) -> Result<
        super::models::member_blacklist_operate_response::MemberBlacklistOperateResponse,
        ApiRequestError<ErrResp>,
    > {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/member_blacklist");

        self.request
            .request::<
                _,
                super::models::member_blacklist_operate_response::MemberBlacklistOperateResponse,
                ErrResp,
            >(&path, Method::POST, None, Some(body))
            .await
    }
}
