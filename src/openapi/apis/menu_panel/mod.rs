use super::super::api::QQApiClient;

pub mod menu;
pub mod panel;

pub struct MenuPanelApis<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> QQApiClient<C> {
    pub fn menu_panel(&self) -> MenuPanelApis<C> {
        MenuPanelApis {
            client: self.clone(),
        }
    }
}
