use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::update_panel_request::UpdatePanelRequest;
use super::models::update_panel_response::UpdatePanelResponse;
use super::PanelApi;

impl<C: HttpClient> PanelApi<C> {
    pub async fn update_panel(
        &self,
        panel_id: &str,
        body: &UpdatePanelRequest,
    ) -> Result<UpdatePanelResponse, ApiRequestError> {
        let panel_id = utf8_percent_encode(panel_id, NON_ALPHANUMERIC);
        let path = format!("v2/panels/{panel_id}");

        self.client
            .request(&path, Method::PUT, None, Some(body))
            .await
    }
}
