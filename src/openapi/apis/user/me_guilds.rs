use http::Method;

use super::super::super::api::{ApiRequestError, HttpClient};
use super::super::super::models::guild::Guild;
use super::UserApis;

impl<C: HttpClient> UserApis<C> {
    pub async fn me_guilds(
        &self,
        before: Option<&str>,
        after: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<Guild>, ApiRequestError> {
        let mut query = Vec::new();
        if let Some(before) = before {
            query.push(("before", before.to_owned()));
        }
        if let Some(after) = after {
            query.push(("after", after.to_owned()));
        }
        if let Some(limit) = limit {
            query.push(("limit", limit.to_string()));
        }

        self.client
            .request::<serde_json::Value, Vec<Guild>>(
                "users/@me/guilds",
                Method::GET,
                Some(&query),
                None,
            )
            .await
    }
}
