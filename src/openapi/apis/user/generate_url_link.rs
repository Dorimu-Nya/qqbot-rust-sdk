use http::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::UserApis;

/// 生成分享链接请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_generate_url_link.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GenerateUrlLinkRequest {
    /// 回传给机器人后台的数据，最长 32 字符
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_data: Option<String>,
}

/// 生成分享链接响应数据
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_generate_url_link.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GenerateUrlLinkData {
    /// 生成的分享链接
    #[serde(default)]
    pub url: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 生成分享链接响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_generate_url_link.post.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GenerateUrlLinkResponse {
    /// 分享链接数据
    #[serde(default)]
    pub data: Option<GenerateUrlLinkData>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> UserApis<C> {
    /// 生成分享链接
    ///
    /// 生成带自定义参数的机器人分享链接，用于邀请用户添加机器人为好友。
    ///
    /// HTTP: `POST /v2/generate_url_link`
    ///
    /// 接口频率限制: 50 QPS
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_generate_url_link.post.html>
    pub async fn generate_url_link(
        &self,
        body: &GenerateUrlLinkRequest,
    ) -> Result<GenerateUrlLinkResponse, ApiRequestError> {
        self.client
            .request("v2/generate_url_link", Method::POST, None, Some(body))
            .await
    }
}
