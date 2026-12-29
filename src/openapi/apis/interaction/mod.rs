use super::super::api::QQApiClient;

pub mod put_interaction;

pub struct InteractionApis {
    pub(crate) client: QQApiClient,
}

impl QQApiClient {
    pub fn interaction(&self) -> InteractionApis {
        InteractionApis {
            client: self.clone(),
        }
    }
}
