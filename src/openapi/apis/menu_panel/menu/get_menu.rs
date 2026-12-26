use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::menu_response::MenuResponse;
use super::MenuApi;

impl<C: HttpClient> MenuApi<C> {
    pub async fn get_menu(&self) -> Result<MenuResponse, ApiRequestError> {
        self.client
            .request::<serde_json::Value, MenuResponse>("v2/menu", Method::GET, None, None)
            .await
    }
}
