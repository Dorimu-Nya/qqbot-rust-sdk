use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::announces::Announces;
use super::models::create_announces_request::CreateAnnouncesRequest;
use super::AnnouncesApi;

impl<C: HttpClient> AnnouncesApi<C> {
    pub async fn create_channel_announces(
        &self,
        channel_id: &str,
        body: &CreateAnnouncesRequest,
    ) -> Result<Announces, ApiRequestError> {
        let path = format!("channels/{channel_id}/announces");
        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
