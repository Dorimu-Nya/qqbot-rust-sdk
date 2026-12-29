use super::super::api::QQApiClient;

pub mod audio;
pub mod channel;
pub mod message;
pub mod permissions;
pub mod pins;
pub mod reaction;
pub mod schedule;
pub mod thread;

pub struct ChannelApis {
    pub(crate) client: QQApiClient,
}

impl QQApiClient {
    pub fn channel(&self) -> ChannelApis {
        ChannelApis {
            client: self.clone(),
        }
    }
}
