use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::MediaImageApi;

impl<C: HttpClient> MediaImageApi<C> {
    /// 删除图片素材
    ///
    /// 删除指定图片，释放数量配额。
    ///
    /// HTTP: `DELETE /v2/media-images/{image_id}/delete`
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/material-management.html>
    pub async fn delete(&self, image_id: &str) -> Result<serde_json::Value, ApiRequestError> {
        let image_id = utf8_percent_encode(image_id, NON_ALPHANUMERIC);
        let path = format!("v2/media-images/{image_id}/delete");

        self.client
            .request::<serde_json::Value, serde_json::Value>(&path, Method::DELETE, None, None)
            .await
    }
}
