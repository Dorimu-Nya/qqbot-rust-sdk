use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime};

use http::{Method, Request};
use serde::de::DeserializeOwned;
use serde::Serialize;
use url::Url;

use crate::openapi::models::get_access_token::{GetAppAccessTokenReq, GetAppAccessTokenResp};

pub use super::http_client::HttpClient;
pub use super::api_request_error::ApiRequestError;
use super::models::err_resp::ErrResp;
use super::constants::{API_BASE_URL, TOKEN_URL, ACCESS_TOKEN_INVALID_CODE};

struct TokenCache {
    last_refresh_time: SystemTime,
    get_token_resp: GetAppAccessTokenResp,
}

pub struct QQApiClient<C> {
    request: Arc<C>,
    app_id: String,
    client_secret: String,
    token: Arc<RwLock<Option<TokenCache>>>,
}

impl<C> QQApiClient<C> {
    pub fn new(request: C, app_id: String, client_secret: String) -> Self {
        Self {
            request: Arc::new(request),
            app_id: app_id,
            client_secret: client_secret,
            token: Arc::new(RwLock::new(None)),
        }
    }
}

impl<C> Clone for QQApiClient<C> {
    fn clone(&self) -> Self {
        Self {
            request: Arc::clone(&self.request),
            app_id: self.app_id.clone(),
            client_secret: self.client_secret.clone(),
            token: Arc::clone(&self.token),
        }
    }
}

impl<C: HttpClient> QQApiClient<C> {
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

        // 构建请求对象
        let mut url = Url::parse(API_BASE_URL)
            .and_then(|base| base.join(path))
            .map_err(|err| ApiRequestError::Transport(Box::new(err)))?;
        if let Some(query) = query {
            url.query_pairs_mut().extend_pairs(query);
        }

        let request = Request::builder()
            .method(method.clone())
            .uri(url.as_str())
            .body(body)
            .unwrap();
        let response = self
            .request
            .send::<_, ResponseBody, ErrResp>(request)
            .await
            .map_err(|err| ApiRequestError::Transport(Box::new(err)))?;
        let status = response.status();
        match response.into_body() {
            Ok(data) => Ok(data),
            // 如果是错误响应且对应的错误码是AccessToken过期，那么执行刷新并重试
            Err(err_body) if err_body.err_code == ACCESS_TOKEN_INVALID_CODE => {
                self.refresh_token().await?;
                let request = Request::builder()
                    .method(method)
                    .uri(url.as_str())
                    .body(body)
                    .unwrap();
                let response = self
                    .request
                    .send::<_, ResponseBody, ErrResp>(request)
                    .await
                    .map_err(|err| ApiRequestError::Transport(Box::new(err)))?;
                let status = response.status();
                match response.into_body() {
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
        let request = Request::builder()
            .method(Method::POST)
            .uri(TOKEN_URL)
            .body(body)
            .map_err(|err| ApiRequestError::Transport(Box::new(err)))?;
        let response = self
            .request
            .send::<GetAppAccessTokenReq, GetAppAccessTokenResp, ErrResp>(request)
            .await
            .map_err(|err| ApiRequestError::Transport(Box::new(err)))?;
        let status = response.status();
        match response.into_body() {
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
