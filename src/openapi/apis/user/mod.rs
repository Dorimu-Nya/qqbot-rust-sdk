use super::super::api::QQApiClient;

pub mod create_direct_message;
pub mod generate_url_link;
pub mod get_user_info;
mod me;
pub mod me_guilds;

pub struct UserApis<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> QQApiClient<C> {
    pub fn user(&self) -> UserApis<C> {
        UserApis {
            client: self.clone(),
        }
    }
}
