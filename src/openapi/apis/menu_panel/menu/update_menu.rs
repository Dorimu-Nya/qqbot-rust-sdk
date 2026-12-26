use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::menu_put_request::MenuPutRequest;
use super::models::menu_put_response::MenuPutResponse;
use super::MenuApi;

impl<C: HttpClient> MenuApi<C> {
    pub async fn update_menu(
        &self,
        body: &MenuPutRequest,
    ) -> Result<MenuPutResponse, ApiRequestError> {
        self.client
            .request("v2/menu", Method::PUT, None, Some(body))
            .await
    }
}
