use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::ScheduleApi;

impl<C: HttpClient> ScheduleApi<C> {
    #[deprecated(note = "频道日程相关接口已下线（20261223）")]
    pub async fn delete_schedule(
        &self,
        channel_id: &str,
        schedule_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("channels/{channel_id}/schedules/{schedule_id}");
        self.client
            .request::<serde_json::Value, serde_json::Value>(
                &path,
                Method::DELETE,
                None,
                None,
            )
            .await
    }
}
