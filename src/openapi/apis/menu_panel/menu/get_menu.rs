use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::models::menu_response::MenuResponse;
use super::MenuApi;

impl MenuApi {
    pub async fn get_menu(&self) -> Result<MenuResponse, ApiRequestError> {
        self.client
            .request::<serde_json::Value, MenuResponse>("v2/menu", Method::GET, None, None)
            .await
    }
}
