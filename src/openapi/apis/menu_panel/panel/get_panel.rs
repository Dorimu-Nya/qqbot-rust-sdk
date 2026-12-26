use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::panel_detail_response::PanelDetailResponse;
use super::PanelApi;

impl<C: HttpClient> PanelApi<C> {
    pub async fn get_panel(
        &self,
        panel_id: &str,
    ) -> Result<PanelDetailResponse, ApiRequestError> {
        let panel_id = utf8_percent_encode(panel_id, NON_ALPHANUMERIC);
        let path = format!("v2/panels/{panel_id}");

        self.client
            .request::<serde_json::Value, PanelDetailResponse>(
                &path,
                Method::GET,
                None,
                None,
            )
            .await
    }
}
