use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::create_panel_request::CreatePanelRequest;
use super::models::create_panel_response::CreatePanelResponse;
use super::PanelApi;

impl<C: HttpClient> PanelApi<C> {
    pub async fn create_panel(
        &self,
        body: &CreatePanelRequest,
    ) -> Result<CreatePanelResponse, ApiRequestError> {
        self.client
            .request("v2/panels", Method::POST, None, Some(body))
            .await
    }
}
