use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod delete_mic;
mod list_voice_channel_members;
pub mod post_audio;
mod put_mic;

pub struct AudioApi {
    pub(crate) client: QQApiClient,
}

impl ChannelApis {
    pub fn audio(&self) -> AudioApi {
        AudioApi {
            client: self.client.clone(),
        }
    }
}
