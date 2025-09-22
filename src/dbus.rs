//! D-Bus interface definitions for UPower and the FreeDesktop ScreenSaver.

use zbus::{
    proxy,
    zvariant::OwnedObjectPath,
};

#[proxy(
    interface = "org.freedesktop.ScreenSaver",
    default_service = "org.freedesktop.ScreenSaver",
    default_path = "/org/freedesktop/ScreenSaver"
)]
pub trait ScreenSaver {
    fn inhibit(&self, application_name: &str, reason: &str) -> zbus::Result<u32>;

    #[zbus(name = "UnInhibit")]
    fn uninhibit(&self, cookie: u32) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.freedesktop.UPower",
    default_service = "org.freedesktop.UPower",
    default_path = "/org/freedesktop/UPower"
)]
pub trait UPower {
    fn enumerate_devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
}

#[proxy(
    interface = "org.freedesktop.UPower.Device",
    default_service = "org.freedesktop.UPower"
)]
pub trait UPowerDevice {
    #[zbus(property)]
    fn online(&self) -> zbus::Result<bool>;

    /// The type of the device. 1 = AC Adapter, 2 = Battery.
    #[zbus(property, name = "Type")]
    fn device_type(&self) -> zbus::Result<u32>;
}
