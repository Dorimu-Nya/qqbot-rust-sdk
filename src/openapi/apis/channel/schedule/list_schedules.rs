use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::schedule::Schedule;
use super::ScheduleApi;

impl<C: HttpClient> ScheduleApi<C> {
    #[deprecated(note = "频道日程相关接口已下线（20261223）")]
    pub async fn list_schedules(
        &self,
        channel_id: &str,
        since: Option<u64>,
    ) -> Result<Vec<Schedule>, ApiRequestError> {
        let path = format!("channels/{channel_id}/schedules");
        let mut query = Vec::new();
        if let Some(since) = since {
            query.push(("since", since.to_string()));
        }
        self.client
            .request::<serde_json::Value, Vec<Schedule>>(
                &path,
                Method::GET,
                Some(&query),
                None,
            )
            .await
    }
}
