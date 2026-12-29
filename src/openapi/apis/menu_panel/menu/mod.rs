use super::super::super::api::QQApiClient;
use super::MenuPanelApis;

mod get_menu;
pub mod models;
mod update_menu;

pub struct MenuApi {
    pub(crate) client: QQApiClient,
}

impl MenuPanelApis {
    pub fn menu(&self) -> MenuApi {
        MenuApi {
            client: self.client.clone(),
        }
    }
}
