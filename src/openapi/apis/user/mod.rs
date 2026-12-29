use super::super::api::QQApiClient;

pub mod create_direct_message;
pub mod generate_url_link;
pub mod get_user_info;
mod me;
pub mod me_guilds;

pub struct UserApis {
    pub(crate) client: QQApiClient,
}

impl QQApiClient {
    pub fn user(&self) -> UserApis {
        UserApis {
            client: self.clone(),
        }
    }
}
