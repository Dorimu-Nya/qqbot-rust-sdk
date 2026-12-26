use http::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::MediaImageApi;

/// 完成图片上传请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/material-management.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompleteMediaImageRequest {
    /// `prepare` 返回的上传任务 ID
    pub upload_id: String,
    /// 上传返回的 ETag（文件 MD5，32 位十六进制）
    pub md5: String,
}

/// 完成图片上传响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/material-management.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CompleteMediaImageResponse {
    /// 图片 ID，用于查询与删除
    #[serde(default)]
    pub image_id: Option<String>,
    /// Markdown 引用链接：`qqbot-media://image/v1/<token>`
    #[serde(default)]
    pub url: Option<String>,
    /// 滑动有效期窗口（秒）
    #[serde(default)]
    pub ttl: Option<u32>,
    /// 临时预览链接（短时效，勿持久化存储）
    #[serde(default)]
    pub preview_url: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> MediaImageApi<C> {
    /// 完成图片上传
    ///
    /// 完成上传并获取可在 Markdown 消息中引用的 `qqbot-media://` 链接。
    ///
    /// HTTP: `POST /v2/media-images/complete`
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/material-management.html>
    pub async fn complete(
        &self,
        body: &CompleteMediaImageRequest,
    ) -> Result<CompleteMediaImageResponse, ApiRequestError> {
        self.client
            .request("v2/media-images/complete", Method::POST, None, Some(body))
            .await
    }
}
