use http::Method;

use super::super::super::api::ApiRequestError;
use super::super::super::models::user::User;
use super::UserApis;

impl UserApis {
    pub async fn me(&self) -> Result<User, ApiRequestError> {
        self.client
            .request::<serde_json::Value, User>("users/@me", Method::GET, None, None)
            .await
    }
}
