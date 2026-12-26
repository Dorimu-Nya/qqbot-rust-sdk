use super::super::api::QQApiClient;

pub mod put_interaction;

pub struct InteractionApis<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> QQApiClient<C> {
    pub fn interaction(&self) -> InteractionApis<C> {
        InteractionApis {
            client: self.clone(),
        }
    }
}
