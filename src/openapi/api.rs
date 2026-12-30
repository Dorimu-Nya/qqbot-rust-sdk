use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime};

use http::header::{AUTHORIZATION, CONTENT_TYPE};
use http::{Method, Request};
use serde::de::DeserializeOwned;
use serde::Serialize;
use url::Url;

use crate::openapi::models::get_access_token::{GetAppAccessTokenReq, GetAppAccessTokenResp};

pub use super::api_request_error::ApiRequestError;
use super::constants::{ACCESS_TOKEN_INVALID_CODE, API_BASE_URL, TOKEN_URL};
use super::http_client::DynHttpClient;
pub use super::http_client::HttpClient;
use super::models::err_resp::ErrResp;

struct TokenCache {
    last_refresh_time: SystemTime,
    get_token_resp: GetAppAccessTokenResp,
}

#[derive(Clone)]
pub struct QQApiClient {
    request: Arc<dyn DynHttpClient>,
    app_id: String,
    client_secret: String,
    token: Arc<RwLock<Option<TokenCache>>>,
}

impl QQApiClient {
    pub fn new<C: HttpClient + 'static>(request: C, app_id: String, client_secret: String) -> Self {
        Self {
            request: Arc::new(request),
            app_id,
            client_secret,
            token: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn request<RequestBody, ResponseBody>(
        &self,
        path: &str,
        method: Method,
        query: Option<&[(&str, String)]>,
        body: Option<&RequestBody>,
    ) -> Result<ResponseBody, ApiRequestError>
    where
        RequestBody: Serialize + Sync + ?Sized,
        ResponseBody: DeserializeOwned,
    {
        // 用已存储的记录判断当前是否需要先刷新一下
        let need_refresh = {
            let guard = self.token.read().unwrap();
            guard.as_ref().is_none_or(|cache| {
                cache
                    .last_refresh_time
                    .checked_add(Duration::from_secs(cache.get_token_resp.expires_in as u64))
                    .is_none_or(|expires_at| expires_at <= SystemTime::now())
            })
        };
        if need_refresh {
            self.refresh_token().await?;
        }
        let access_token = self
            .token
            .read()
            .unwrap()
            .as_ref()
            .unwrap()
            .get_token_resp
            .access_token
            .clone();

        // 构建请求对象
        let mut url = Url::parse(API_BASE_URL)
            .and_then(|base| base.join(path))
            .map_err(|err| ApiRequestError::Transport(Box::new(err)))?;
        if let Some(query) = query {
            url.query_pairs_mut().extend_pairs(query);
        }

        let body_bytes = body
            .map(serde_json::to_vec)
            .transpose()
            .map_err(|err| ApiRequestError::Transport(Box::new(err)))?;

        let mut builder = Request::builder()
            .method(method.clone())
            .uri(url.as_str())
            .header(AUTHORIZATION, format!("QQBot {access_token}"));
        if body_bytes.is_some() {
            builder = builder.header(CONTENT_TYPE, "application/json");
        }
        let request = builder.body(body_bytes.clone()).unwrap();
        let response = self
            .request
            .send_boxed(request)
            .await
            .map_err(ApiRequestError::Transport)?;
        let status = response.status();
        let bytes = response.into_body();
        let parsed = if status.is_success() {
            let slice = if bytes.is_empty() {
                b"null".as_slice()
            } else {
                &bytes
            };
            Ok(serde_json::from_slice::<ResponseBody>(slice).map_err(|source| {
                ApiRequestError::Deserialize {
                    source,
                    body: String::from_utf8_lossy(&bytes).into_owned(),
                }
            })?)
        } else {
            Err(serde_json::from_slice::<ErrResp>(&bytes).map_err(|source| {
                ApiRequestError::Deserialize {
                    source,
                    body: String::from_utf8_lossy(&bytes).into_owned(),
                }
            })?)
        };
        match parsed {
            Ok(data) => Ok(data),
            // 如果是错误响应且对应的错误码是AccessToken过期，那么执行刷新并重试
            Err(err_body) if err_body.err_code == ACCESS_TOKEN_INVALID_CODE => {
                let new_token = self.refresh_token().await?;
                let mut builder = Request::builder()
                    .method(method)
                    .uri(url.as_str())
                    .header(AUTHORIZATION, format!("QQBot {}", new_token.access_token));
                if body_bytes.is_some() {
                    builder = builder.header(CONTENT_TYPE, "application/json");
                }
                let request = builder.body(body_bytes).unwrap();
                let response = self
                    .request
                    .send_boxed(request)
                    .await
                    .map_err(ApiRequestError::Transport)?;
                let status = response.status();
                let bytes = response.into_body();
                let parsed = if status.is_success() {
                    let slice = if bytes.is_empty() {
                        b"null".as_slice()
                    } else {
                        &bytes
                    };
                    Ok(serde_json::from_slice::<ResponseBody>(slice).map_err(|source| {
                        ApiRequestError::Deserialize {
                            source,
                            body: String::from_utf8_lossy(&bytes).into_owned(),
                        }
                    })?)
                } else {
                    Err(serde_json::from_slice::<ErrResp>(&bytes).map_err(|source| {
                        ApiRequestError::Deserialize {
                            source,
                            body: String::from_utf8_lossy(&bytes).into_owned(),
                        }
                    })?)
                };
                match parsed {
                    Ok(data) => Ok(data),
                    Err(body) => Err(ApiRequestError::Response { status, body }),
                }
            }
            Err(body) => Err(ApiRequestError::Response { status, body }),
        }
    }

    async fn refresh_token(&self) -> Result<GetAppAccessTokenResp, ApiRequestError> {
        let body = GetAppAccessTokenReq {
            client_secret: self.client_secret.clone(),
            app_id: self.app_id.clone(),
        };
        let body_bytes =
            serde_json::to_vec(&body).map_err(|err| ApiRequestError::Transport(Box::new(err)))?;
        let request = Request::builder()
            .method(Method::POST)
            .uri(TOKEN_URL)
            .header(CONTENT_TYPE, "application/json")
            .body(Some(body_bytes))
            .map_err(|err| ApiRequestError::Transport(Box::new(err)))?;
        let response = self
            .request
            .send_boxed(request)
            .await
            .map_err(ApiRequestError::Transport)?;
        let status = response.status();
        let bytes = response.into_body();
        let parsed = if status.is_success() {
            let slice = if bytes.is_empty() {
                b"null".as_slice()
            } else {
                &bytes
            };
            Ok(
                serde_json::from_slice::<GetAppAccessTokenResp>(slice).map_err(|source| {
                    ApiRequestError::Deserialize {
                        source,
                        body: String::from_utf8_lossy(&bytes).into_owned(),
                    }
                })?,
            )
        } else {
            Err(serde_json::from_slice::<ErrResp>(&bytes).map_err(|source| {
                ApiRequestError::Deserialize {
                    source,
                    body: String::from_utf8_lossy(&bytes).into_owned(),
                }
            })?)
        };
        match parsed {
            Ok(token) => {
                *self.token.write().unwrap() = Some(TokenCache {
                    last_refresh_time: SystemTime::now(),
                    get_token_resp: token.clone(),
                });
                Ok(token)
            }
            Err(body) => Err(ApiRequestError::Response { status, body }),
        }
    }
}
