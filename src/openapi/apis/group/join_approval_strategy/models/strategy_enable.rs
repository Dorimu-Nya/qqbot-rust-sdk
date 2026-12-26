use serde::{Deserialize, Serialize};

/// 入群自动审批策略启用状态
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_join_approval_strategy.get.html>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StrategyEnable {
    /// 启用
    On,
    /// 关闭
    Off,
}
