use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::signal::Signal;
use trouble_host::prelude::*;

/// BLE Service UUIDs
/// Primary provisioning service UUID
pub const PROVISIONING_SERVICE_UUID: Uuid = Uuid::new_long([
    0x00, 0x00, 0xFF, 0x10, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

/// Characteristic UUIDs
/// WiFi SSID characteristic (write)
pub const SSID_CHAR_UUID: Uuid = Uuid::new_long([
    0x00, 0x00, 0xFF, 0x11, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

/// WiFi Password characteristic (write)
pub const PASSWORD_CHAR_UUID: Uuid = Uuid::new_long([
    0x00, 0x00, 0xFF, 0x12, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

/// Station code characteristic (write)
pub const STATION_CHAR_UUID: Uuid = Uuid::new_long([
    0x00, 0x00, 0xFF, 0x13, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

/// Status characteristic (read, notify)
pub const STATUS_CHAR_UUID: Uuid = Uuid::new_long([
    0x00, 0x00, 0xFF, 0x14, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

/// Signal to notify when provisioning is complete
pub static PROVISIONING_COMPLETE: Signal<NoopRawMutex, ()> = Signal::new();

/// BLE GATT Server for provisioning
pub struct ProvisioningGattServer;

impl ProvisioningGattServer {
    /// Build the GATT attribute table for provisioning
    pub fn build_gatt_table(
        table: &mut AttributeTable<'_, 'static, NoopRawMutex>,
    ) -> Result<ProvisioningCharacteristics, ()> {
        // Add provisioning service
        let service_handle = table.add_service(Service::new(PROVISIONING_SERVICE_UUID))?;

        // SSID characteristic (write)
        let ssid_handle = table.add_characteristic(
            service_handle,
            Characteristic::new(
                SSID_CHAR_UUID,
                &[CharacteristicProp::Write, CharacteristicProp::WriteWithoutResponse],
                &[0u8; 32],
            ),
        )?;

        // Password characteristic (write)
        let password_handle = table.add_characteristic(
            service_handle,
            Characteristic::new(
                PASSWORD_CHAR_UUID,
                &[CharacteristicProp::Write, CharacteristicProp::WriteWithoutResponse],
                &[0u8; 64],
            ),
        )?;

        // Station code characteristic (write)
        let station_handle = table.add_characteristic(
            service_handle,
            Characteristic::new(
                STATION_CHAR_UUID,
                &[CharacteristicProp::Write, CharacteristicProp::WriteWithoutResponse],
                &[0u8; 8],
            ),
        )?;

        // Status characteristic (read, notify)
        let status_handle = table.add_characteristic(
            service_handle,
            Characteristic::new(
                STATUS_CHAR_UUID,
                &[CharacteristicProp::Read, CharacteristicProp::Notify],
                &[0u8; 1],
            ),
        )?;

        Ok(ProvisioningCharacteristics {
            ssid: ssid_handle.value_handle,
            password: password_handle.value_handle,
            station: station_handle.value_handle,
            status: status_handle.value_handle,
        })
    }
}

/// Handles to provisioning characteristics
pub struct ProvisioningCharacteristics {
    pub ssid: Characteristic,
    pub password: Characteristic,
    pub station: Characteristic,
    pub status: Characteristic,
}
