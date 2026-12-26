use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::super::super::super::models::member::Member;
use super::MembersApi;

impl<C: HttpClient> MembersApi<C> {
    pub async fn guild_member(
        &self,
        guild_id: &str,
        user_id: &str,
    ) -> Result<Member, ApiRequestError> {
        let path = format!("guilds/{guild_id}/members/{user_id}");
        self.client
            .request::<serde_json::Value, Member>(&path, Method::GET, None, None)
            .await
    }
}
