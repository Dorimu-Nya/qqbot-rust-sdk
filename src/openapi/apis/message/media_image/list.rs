use http::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::MediaImageApi;

/// 有效图片素材条目
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/material-management.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MediaImageItem {
    /// 图片 ID
    #[serde(default)]
    pub image_id: Option<String>,
    /// Markdown 引用链接
    #[serde(default)]
    pub url: Option<String>,
    /// 上传时的文件名
    #[serde(default)]
    pub file_name: Option<String>,
    /// 临时预览链接（短时效，勿持久化存储）
    #[serde(default)]
    pub preview_url: Option<String>,
    /// 上传时间（Unix 秒）
    #[serde(default)]
    pub created_at: Option<i64>,
    /// 过期时间（Unix 秒），每次被引用后自动顺延
    #[serde(default)]
    pub expires_at: Option<i64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 查询有效图片列表响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/material-management.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ListMediaImagesResponse {
    /// 图片列表
    #[serde(default)]
    pub images: Vec<MediaImageItem>,
    /// 下一页游标，为空表示末页
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// 当前有效图片总数
    #[serde(default)]
    pub total: Option<u64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> MediaImageApi<C> {
    /// 查询有效图片列表
    ///
    /// 查询当前机器人的有效图片列表，按上传时间倒序。
    ///
    /// HTTP: `GET /v2/media-images`
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/material-management.html>
    pub async fn list(
        &self,
        cursor: Option<&str>,
    ) -> Result<ListMediaImagesResponse, ApiRequestError> {
        let mut params = Vec::new();
        if let Some(cursor) = cursor {
            params.push(("cursor", cursor.to_owned()));
        }

        self.client
            .request::<serde_json::Value, ListMediaImagesResponse>(
                "v2/media-images",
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
