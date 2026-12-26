use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::message_ext_info::MessageExtInfo;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMessageResponse {
    pub id: Option<String>,
    pub timestamp: Option<String>,
    /// 扩展信息（包含 `ref_idx` 等）
    #[serde(default)]
    pub ext_info: Option<MessageExtInfo>,
    #[serde(default)]
    pub code: Option<i64>,
    #[serde(default)]
    pub err_code: Option<i64>,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub trace_id: Option<String>,
    #[serde(flatten, default)]
    pub extra: BTreeMap<String, Value>,
}
