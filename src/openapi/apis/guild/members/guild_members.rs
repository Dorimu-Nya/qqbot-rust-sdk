use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::super::super::super::models::member::Member;
use super::MembersApi;

impl<C: HttpClient> MembersApi<C> {
    pub async fn guild_members(
        &self,
        guild_id: &str,
        after: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<Member>, ApiRequestError> {
        let path = format!("guilds/{guild_id}/members");
        let mut query = Vec::new();
        if let Some(after) = after {
            query.push(("after", after.to_owned()));
        }
        if let Some(limit) = limit {
            query.push(("limit", limit.to_string()));
        }

        self.client
            .request::<serde_json::Value, Vec<Member>>(
                &path,
                Method::GET,
                Some(&query),
                None,
            )
            .await
    }
}
