use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::GroupApis;

/// 群基本信息
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_info.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GroupInfo {
    /// 群 OpenID
    #[serde(default)]
    pub group_openid: Option<String>,
    /// 群名称
    #[serde(default)]
    pub group_name: Option<String>,
    /// 群简介
    #[serde(default)]
    pub group_finger_memo: Option<String>,
    /// 群分类
    #[serde(default)]
    pub group_class_text: Option<String>,
    /// 群标签列表
    #[serde(default)]
    pub group_tags: Vec<String>,
    /// 群成员人数
    #[serde(default)]
    pub group_member_num: Option<u64>,
    /// 跨应用关联群 OpenID，当绑定了 3 方应用时有效
    #[serde(default)]
    pub union_group_openid: Option<String>,
    /// 群主 OpenID
    #[serde(default)]
    pub owner_openid: Option<String>,
    /// 群主在应用/开放平台下的统一标识（如有）
    #[serde(default)]
    pub owner_union_openid: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> GroupApis<C> {
    /// 获取群基本信息
    ///
    /// 获取指定群的基本信息。
    ///
    /// HTTP: `GET /v2/groups/{group_openid}/info`
    ///
    /// 接口频率限制: 30 QPS
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_info.get.html>
    pub async fn get_group_info(&self, group_openid: &str) -> Result<GroupInfo, ApiRequestError> {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/info");

        self.client
            .request::<serde_json::Value, GroupInfo>(&path, Method::GET, None, None)
            .await
    }
}
