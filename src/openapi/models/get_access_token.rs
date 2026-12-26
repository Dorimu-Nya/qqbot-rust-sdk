/// 获取访问凭证的请求和响应定义
/// 参照文档 https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/access-token.htm
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAppAccessTokenReq {
    #[serde(rename = "appId")]
    pub app_id: String,
    #[serde(rename = "clientSecret")]
    pub client_secret: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAppAccessTokenResp {
    pub access_token: String,
    pub expires_in: u32
}