use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::panels_response::PanelsResponse;
use super::PanelApi;

impl<C: HttpClient> PanelApi<C> {
    pub async fn list_panels(
        &self,
        scope: &str,
        cursor: Option<&str>,
        limit: Option<u32>,
    ) -> Result<PanelsResponse, ApiRequestError> {
        let mut query = vec![("scope", scope.to_owned())];
        if let Some(cursor) = cursor {
            query.push(("cursor", cursor.to_owned()));
        }
        if let Some(limit) = limit {
            query.push(("limit", limit.to_string()));
        }

        self.client
            .request::<serde_json::Value, PanelsResponse>(
                "v2/panels",
                Method::GET,
                Some(&query),
                None,
            )
            .await
    }
}
