use std::time::Duration;

pub const API_BASE_URL: &str = "https://api.sgroup.qq.com/";
pub const TOKEN_URL: &str = "https://bots.qq.com/app/getAppAccessToken";
pub const REFRESH_MARGIN: Duration = Duration::from_secs(60);

pub const ACCESS_TOKEN_INVALID_CODE: u64 = 40011027;