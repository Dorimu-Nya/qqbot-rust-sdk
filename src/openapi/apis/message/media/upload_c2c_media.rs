use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::MediaApi;

impl<C: HttpClient> MediaApi<C> {
    pub async fn upload_c2c_media(
        &self,
        openid: &str,
        body: &super::models::upload_media_request::UploadMediaRequest,
    ) -> Result<super::models::upload_media_response::UploadMediaResponse, ApiRequestError>
    {
        let openid = utf8_percent_encode(openid, NON_ALPHANUMERIC);
        let path = format!("v2/users/{openid}/files");

        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
