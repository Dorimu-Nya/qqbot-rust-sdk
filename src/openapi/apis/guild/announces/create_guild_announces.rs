use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::announces::Announces;
use super::models::create_announces_request::CreateAnnouncesRequest;
use super::AnnouncesApi;

impl<C: HttpClient> AnnouncesApi<C> {
    #[deprecated(note = "频道公告接口已下线")]
    pub async fn create_guild_announces(
        &self,
        guild_id: &str,
        body: &CreateAnnouncesRequest,
    ) -> Result<Announces, ApiRequestError> {
        let path = format!("guilds/{guild_id}/announces");
        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
