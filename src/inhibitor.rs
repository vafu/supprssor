use anyhow::Result;
use log::{error, info, warn};

use crate::dbus::{ScreenSaverProxy, UPowerDeviceProxy};

pub struct Inhibitor<'a> {
    pub cookie: Option<u32>,
    pub idle_inhibitor_proxy: ScreenSaverProxy<'a>,
    pub power_proxy: UPowerDeviceProxy<'a>,
}

impl<'a> Inhibitor<'a> {
    pub async fn update_state(&mut self) -> Result<()> {
        let is_on_ac = match self.power_proxy.online().await {
            Ok(status) => status,
            Err(e) => {
                error!("Could not get power status: {}. Releasing inhibitor.", e);
                if let Some(cookie) = self.cookie.take() {
                    warn!("Attempting to release inhibitor due to power status error.");
                    self.idle_inhibitor_proxy.uninhibit(cookie).await?;
                }
                return Err(e.into());
            }
        };

        let is_inhibited = self.cookie.is_some();

        match (is_on_ac, is_inhibited) {
            (true, false) => {
                info!("AC power detected. Inhibiting hypridle.");
                let app_name = "suppressor";
                let reason = "AC power is connected";
                self.cookie = Some(self.idle_inhibitor_proxy.inhibit(app_name, reason).await?);
            }
            (false, true) => {
                info!("Running on battery. Releasing hypridle inhibition.");
                if let Some(cookie) = self.cookie.take() {
                    self.idle_inhibitor_proxy.uninhibit(cookie).await?;
                }
            }
            (true, true) | (false, false) => { /* No change needed */ }
        }
        Ok(())
    }
}
