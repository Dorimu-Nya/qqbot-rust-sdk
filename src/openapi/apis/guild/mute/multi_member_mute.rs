use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::guild_mute_multi_member_request::GuildMuteMultiMemberRequest;
use super::models::guild_mute_multi_member_response::GuildMuteMultiMemberResponse;
use super::MuteApi;

impl<C: HttpClient> MuteApi<C> {
    pub async fn multi_member_mute(
        &self,
        guild_id: &str,
        body: &GuildMuteMultiMemberRequest,
    ) -> Result<GuildMuteMultiMemberResponse, ApiRequestError> {
        let path = format!("guilds/{guild_id}/mute");
        self.client
            .request(&path, Method::PATCH, None, Some(body))
            .await
    }
}
