use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::GroupApis;

/// 入群验证问答
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_join_request_list.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReviewQA {
    /// 管理员设置的问题
    #[serde(default)]
    pub question: Option<String>,
    /// 申请人填写的答案
    #[serde(default)]
    pub answer: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 用户入群验证信息
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_join_request_list.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VerifyInfo {
    /// 入群验证方式：`verify_message` / `admin_review_qa`
    #[serde(default)]
    pub method: Option<String>,
    /// 验证消息内容
    #[serde(default)]
    pub verify_message: Option<String>,
    /// 问答列表
    #[serde(default)]
    pub review_qa_list: Vec<ReviewQA>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 入群申请记录
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_join_request_list.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JoinRequest {
    /// 申请 ID，需要在审批接口回传
    #[serde(default)]
    pub join_request_id: Option<String>,
    /// 安全提示语
    #[serde(default)]
    pub risk_tips: Option<String>,
    /// 用户在应用/开放平台下的统一标识（如有）
    #[serde(default)]
    pub union_openid: Option<String>,
    /// 申请人 OpenID
    #[serde(default)]
    pub member_openid: Option<String>,
    /// 申请人昵称
    #[serde(default)]
    pub username: Option<String>,
    /// 申请时间戳（RFC3339 格式）
    #[serde(default)]
    pub apply_at: Option<String>,
    /// 申请来源：`self_apply` 主动申请，`invited` 被邀请
    #[serde(default)]
    pub apply_source: Option<String>,
    /// 邀请人 OpenID（`apply_source=invited` 时有效）
    #[serde(default)]
    pub invited_by: Option<String>,
    /// 是否为机器人账号
    #[serde(default)]
    pub bot: Option<bool>,
    /// 用户入群验证方式
    #[serde(default)]
    pub verify_info: Option<VerifyInfo>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 入群申请列表响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_join_request_list.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JoinRequestListResponse {
    /// 入群申请列表
    #[serde(default)]
    pub list: Vec<JoinRequest>,
    /// 下一页游标，空串表示已到末页
    #[serde(default)]
    pub next_cursor: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> GroupApis<C> {
    /// 入群申请列表拉取
    ///
    /// 拉取入群申请列表，支持分页。机器人需拥有群管理员身份。
    ///
    /// HTTP: `GET /v2/groups/{group_openid}/join_request_list`
    ///
    /// 接口频率限制: 30 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_join_request_list.get.html>
    pub async fn get_join_request_list(
        &self,
        group_openid: &str,
        cursor: Option<&str>,
        limit: Option<u32>,
    ) -> Result<JoinRequestListResponse, ApiRequestError> {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/join_request_list");
        let mut params = Vec::new();
        if let Some(cursor) = cursor {
            params.push(("cursor", cursor.to_owned()));
        }
        if let Some(limit) = limit {
            params.push(("limit", limit.to_string()));
        }

        self.client
            .request::<serde_json::Value, JoinRequestListResponse>(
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
