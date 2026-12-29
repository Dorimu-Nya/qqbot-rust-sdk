use super::super::api::QQApiClient;

pub mod menu;
pub mod panel;

pub struct MenuPanelApis {
    pub(crate) client: QQApiClient,
}

impl QQApiClient {
    pub fn menu_panel(&self) -> MenuPanelApis {
        MenuPanelApis {
            client: self.clone(),
        }
    }
}
