use http::Method;
use serde::{Deserialize, Serialize};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::AudioApi;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PostAudioRequest {
    #[serde(default)]
    pub audio_url: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub status: Option<i32>,
}

impl<C: HttpClient> AudioApi<C> {
    pub async fn post_audio(
        &self,
        channel_id: &str,
        body: &PostAudioRequest,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("channels/{channel_id}/audio");
        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
