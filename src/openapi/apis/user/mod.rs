use super::super::api::QQApiClient;

pub mod create_direct_message;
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
