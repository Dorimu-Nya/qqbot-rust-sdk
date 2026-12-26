use super::super::super::api::QQApiClient;
use super::MenuPanelApis;

mod get_menu;
pub mod models;
mod update_menu;

pub struct MenuApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> MenuPanelApis<C> {
    pub fn menu(&self) -> MenuApi<C> {
        MenuApi {
            client: self.client.clone(),
        }
    }
}
