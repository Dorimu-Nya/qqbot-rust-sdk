use http::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::MediaImageApi;

/// 申请图片上传请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/material-management.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrepareMediaImageRequest {
    /// 文件名（含扩展名，如 `kline.png`）
    pub file_name: String,
    /// 文件大小（字节，不超过 10MB）
    pub file_size: u64,
    /// 图片 MIME 类型：`image/png` / `image/jpeg` / `image/gif` / `image/webp`
    pub content_type: String,
    /// 文件内容 MD5（32 位十六进制）
    pub md5: String,
    /// 文件内容 SHA1（40 位十六进制）
    pub sha1: String,
}

/// 申请图片上传响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/material-management.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PrepareMediaImageResponse {
    /// 上传任务 ID，4 小时内有效
    #[serde(default)]
    pub upload_id: Option<String>,
    /// 预签名上传 URL，使用 HTTP PUT 直传图片二进制
    #[serde(default)]
    pub presigned_url: Option<String>,
    /// 预签名 URL 有效期（秒）
    #[serde(default)]
    pub expires_in: Option<u32>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> MediaImageApi<C> {
    /// 申请图片上传
    ///
    /// 获取预签名上传 URL，直传图片后需调用 `complete` 完成上传。
    ///
    /// HTTP: `POST /v2/media-images/prepare`
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/material-management.html>
    pub async fn prepare(
        &self,
        body: &PrepareMediaImageRequest,
    ) -> Result<PrepareMediaImageResponse, ApiRequestError> {
        self.client
            .request("v2/media-images/prepare", Method::POST, None, Some(body))
            .await
    }
}
