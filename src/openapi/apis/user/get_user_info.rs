use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::UserApis;

/// 用户基本信息
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_info.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserInfo {
    /// 跨应用关联用户 OpenID，当绑定了 3 方应用时有效
    #[serde(default)]
    pub union_openid: Option<String>,
    /// 用户名
    #[serde(default)]
    pub username: Option<String>,
    /// 用户头像原图
    #[serde(default)]
    pub avatar: Option<String>,
    /// 是否接收主动推送。`true`: 接受主动推送
    #[serde(default)]
    pub allow_proactive_msg: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> UserApis<C> {
    /// 获取用户基本信息
    ///
    /// 获取指定 OpenID 的用户信息。
    ///
    /// HTTP: `GET /v2/users/{user_openid}/info`
    ///
    /// 接口频率限制: 10 QPS
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_info.get.html>
    pub async fn get_user_info(&self, user_openid: &str) -> Result<UserInfo, ApiRequestError> {
        let user_openid = utf8_percent_encode(user_openid, NON_ALPHANUMERIC);
        let path = format!("v2/users/{user_openid}/info");

        self.client
            .request::<serde_json::Value, UserInfo>(&path, Method::GET, None, None)
            .await
    }
}
