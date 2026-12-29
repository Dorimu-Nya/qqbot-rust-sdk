use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod create_thread;
mod delete_thread;
mod get_thread;
mod list_threads;
pub mod models;

pub struct ThreadApi {
    pub(crate) client: QQApiClient,
}

impl ChannelApis {
    pub fn thread(&self) -> ThreadApi {
        ThreadApi {
            client: self.client.clone(),
        }
    }
}
