use super::super::super::api::QQApiClient;
use super::MenuPanelApis;

mod create_panel;
mod delete_panel;
mod get_panel;
mod list_panels;
pub mod models;
mod update_panel;
mod update_panel_target;

pub struct PanelApi {
    pub(crate) client: QQApiClient,
}

impl MenuPanelApis {
    pub fn panel(&self) -> PanelApi {
        PanelApi {
            client: self.client.clone(),
        }
    }
}
