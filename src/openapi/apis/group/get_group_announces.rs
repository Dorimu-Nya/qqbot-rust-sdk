use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::GroupApis;

/// 群公告或入群须知条目
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_announces.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GroupAnnouncement {
    /// 内容
    #[serde(default)]
    pub content: Option<String>,
    /// 发布时间（RFC3339 格式）
    #[serde(default)]
    pub publish_time: Option<String>,
    /// 是否置顶（入群须知恒为 false）
    #[serde(default)]
    pub pinned: Option<bool>,
    /// 发布人 OpenID
    #[serde(default)]
    pub publisher_openid: Option<String>,
    /// 发布人昵称
    #[serde(default)]
    pub publisher_name: Option<String>,
    /// 已读人数（入群须知恒为 0）
    #[serde(default)]
    pub read_count: Option<u64>,
    /// 图片 URL 列表
    #[serde(default)]
    pub images: Vec<String>,
    /// 类型：`announcement`-公告 / `instruction`-入群须知
    #[serde(rename = "type", default)]
    pub announce_type: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 查询群公告列表响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_announces.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GroupAnnouncesResponse {
    /// 公告与入群须知合并列表，按时间倒序；入群须知仅在首页出现且排在最前
    #[serde(default)]
    pub announces: Vec<GroupAnnouncement>,
    /// 下一页游标，空表示没有更多
    #[serde(default)]
    pub next_cursor: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> GroupApis<C> {
    /// 查询群公告列表
    ///
    /// 分页查询群公告列表，返回公告与入群须知合并列表。
    ///
    /// HTTP: `GET /v2/groups/{group_openid}/announces`
    ///
    /// 接口频率限制: 30 QPS
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_announces.get.html>
    pub async fn get_group_announces(
        &self,
        group_openid: &str,
        cursor: Option<&str>,
        limit: Option<u32>,
    ) -> Result<GroupAnnouncesResponse, ApiRequestError> {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/announces");
        let mut params = Vec::new();
        if let Some(cursor) = cursor {
            params.push(("cursor", cursor.to_owned()));
        }
        if let Some(limit) = limit {
            params.push(("limit", limit.to_string()));
        }

        self.client
            .request::<serde_json::Value, GroupAnnouncesResponse>(
                &path,
                Method::GET,
                if params.is_empty() {
                    None
                } else {
                    Some(&params)
                },
                None,
            )
            .await
    }
}
