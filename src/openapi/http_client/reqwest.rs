use http::{Request, Response};

use super::HttpClient;

impl HttpClient for reqwest::Client {
    type Error = reqwest::Error;

    async fn send(
        &self,
        request: Request<Option<Vec<u8>>>,
    ) -> Result<Response<Vec<u8>>, Self::Error> {
        let (parts, body) = request.into_parts();
        let mut builder = self
            .request(parts.method, parts.uri.to_string())
            .headers(parts.headers);
        if let Some(bytes) = body {
            builder = builder.body(bytes);
        }

        let resp = builder.send().await?;
        let status = resp.status();
        let version = resp.version();
        let headers = resp.headers().clone();
        let bytes = resp.bytes().await?.to_vec();

        let mut response = Response::new(bytes);
        *response.status_mut() = status;
        *response.version_mut() = version;
        *response.headers_mut() = headers;
        Ok(response)
    }
}
