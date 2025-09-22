//! Power-related utilities, like finding the AC adapter.

use crate::dbus::{UPowerDeviceProxy, UPowerProxy};
use anyhow::{Result, bail};
use log::{debug, info};
use zbus::{Connection, zvariant::OwnedObjectPath};

/// Discovers the D-Bus object path for the primary AC power adapter.
pub async fn find_ac_adapter_path(connection: &Connection) -> Result<OwnedObjectPath> {
    info!("Discovering UPower AC adapter...");
    let upower_proxy = UPowerProxy::new(connection).await?;
    let devices = upower_proxy.enumerate_devices().await?;
    debug!("UPower enumerated devices: {:?}", devices);

    for device_path in devices {
        let device_proxy = UPowerDeviceProxy::builder(connection)
            .path(&device_path)?
            .build()
            .await?;

        debug!("proxy for: {:?}", device_proxy.device_type().await);
        // The UPower spec defines type 1 as "AC Power".
        if let Ok(1) = device_proxy.device_type().await {
            info!("Found AC adapter: {}", device_path);
            return Ok(device_path);
        }
    }

    bail!("Could not find a UPower device of type 'AC Power'.");
}
