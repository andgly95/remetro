//! BLE GATT Service for WiFi Provisioning
//!
//! This module defines the BLE GATT service structure for WiFi provisioning.
//! The actual BLE implementation requires enabling Bluetooth in ESP-IDF config.
//!
//! Service UUID: 0000ff10-0000-1000-8000-00805f9b34fb
//! Characteristics:
//!   - SSID (FF11): Write WiFi network name
//!   - Password (FF12): Write WiFi password
//!   - Station (FF13): Write WMATA station code
//!   - Status (FF14): Read provisioning status
//!
//! To enable BLE, add to sdkconfig.defaults:
//! ```
//! CONFIG_BT_ENABLED=y
//! CONFIG_BT_BLUEDROID_ENABLED=y
//! CONFIG_BT_BLE_ENABLED=y
//! ```

use crate::provisioning::{update_credentials, update_status, NvsStorage, ProvisioningStatus};

// Service and Characteristic UUIDs (match Flutter app)
// These use the 16-bit UUID form in the Bluetooth Base UUID
pub const SERVICE_UUID: u16 = 0xFF10;
pub const CHAR_SSID_UUID: u16 = 0xFF11;
pub const CHAR_PASSWORD_UUID: u16 = 0xFF12;
pub const CHAR_STATION_UUID: u16 = 0xFF13;
pub const CHAR_STATUS_UUID: u16 = 0xFF14;

/// Full 128-bit UUIDs for the service and characteristics
pub mod full_uuids {
    pub const SERVICE: &str = "0000ff10-0000-1000-8000-00805f9b34fb";
    pub const SSID: &str = "0000ff11-0000-1000-8000-00805f9b34fb";
    pub const PASSWORD: &str = "0000ff12-0000-1000-8000-00805f9b34fb";
    pub const STATION: &str = "0000ff13-0000-1000-8000-00805f9b34fb";
    pub const STATUS: &str = "0000ff14-0000-1000-8000-00805f9b34fb";
}

/// BLE Provisioning Service state
pub struct BleProvisioning {
    // Store received credentials
    ssid: String,
    password: String,
    station_code: String,
}

impl BleProvisioning {
    pub fn new() -> Self {
        Self {
            ssid: String::new(),
            password: String::new(),
            station_code: String::new(),
        }
    }

    /// Handle SSID write from BLE client
    pub fn set_ssid(&mut self, data: &[u8]) {
        self.ssid = String::from_utf8_lossy(data).trim_end_matches('\0').to_string();
        log::info!("BLE: Received SSID: {}", self.ssid);
    }

    /// Handle password write from BLE client
    pub fn set_password(&mut self, data: &[u8]) {
        self.password = String::from_utf8_lossy(data).trim_end_matches('\0').to_string();
        log::info!("BLE: Received password (length: {})", self.password.len());
    }

    /// Handle station code write from BLE client
    pub fn set_station_code(&mut self, data: &[u8]) {
        self.station_code = String::from_utf8_lossy(data).trim_end_matches('\0').to_string();
        log::info!("BLE: Received station code: {}", self.station_code);
    }

    /// Check if we have complete credentials
    pub fn has_credentials(&self) -> bool {
        !self.ssid.is_empty() && !self.password.is_empty()
    }

    /// Get the SSID
    pub fn ssid(&self) -> &str {
        &self.ssid
    }

    /// Get the password
    pub fn password(&self) -> &str {
        &self.password
    }

    /// Get the station code
    pub fn station_code(&self) -> &str {
        &self.station_code
    }

    /// Commit credentials to global state and optionally save to NVS
    pub fn commit_credentials(&self, nvs: Option<&mut NvsStorage>) {
        update_credentials(
            self.ssid.clone(),
            self.password.clone(),
            self.station_code.clone(),
        );
        update_status(ProvisioningStatus::Connecting);

        if let Some(storage) = nvs {
            let config = crate::provisioning::ProvisioningConfig {
                ssid: self.ssid.clone(),
                password: self.password.clone(),
                station_code: self.station_code.clone(),
            };
            if let Err(e) = storage.save_config(&config) {
                log::error!("Failed to save credentials to NVS: {:?}", e);
            }
        }

        log::info!("Credentials committed, ready to connect to WiFi");
    }

    /// Get current status as a byte for BLE notification
    pub fn status_byte() -> u8 {
        match crate::provisioning::get_status() {
            ProvisioningStatus::NotProvisioned => 0,
            ProvisioningStatus::Connecting => 1,
            ProvisioningStatus::Connected => 2,
            ProvisioningStatus::Failed => 3,
        }
    }
}

impl Default for BleProvisioning {
    fn default() -> Self {
        Self::new()
    }
}

/// Generate device name from MAC address bytes
/// Returns something like "reMetro-A1B2"
pub fn generate_device_name(mac_bytes: &[u8; 6]) -> String {
    format!("reMetro-{:02X}{:02X}", mac_bytes[4], mac_bytes[5])
}

// =============================================================================
// BLE GATT Server Implementation
// =============================================================================
//
// To implement the actual BLE GATT server, you need to:
//
// 1. Enable Bluetooth in sdkconfig.defaults:
//    CONFIG_BT_ENABLED=y
//    CONFIG_BT_BLUEDROID_ENABLED=y
//    CONFIG_BT_BLE_ENABLED=y
//    CONFIG_BT_BLE_42_FEATURES_SUPPORTED=y
//
// 2. Use the esp-idf-svc BLE APIs:
//    use esp_idf_svc::bt::ble::gap::{BleGapEvent, EspBleGap};
//    use esp_idf_svc::bt::ble::gatt::server::{EspGatts, GattsEvent};
//    use esp_idf_svc::bt::{BdAddr, BtDriver, BtUuid};
//
// 3. Create a GATT server with the provisioning service:
//    - Register the service UUID (0xFF10)
//    - Add characteristics for SSID, password, station, status
//    - Handle write events to store credentials
//    - Send notifications when status changes
//
// 4. Start advertising with device name "reMetro-XXXX"
//
// Example flow:
//   a. Initialize BT driver with modem
//   b. Create GAP and GATTS instances
//   c. Set device name from MAC address
//   d. Register service and characteristics
//   e. Start advertising
//   f. Handle connection events
//   g. Handle write events -> store credentials
//   h. When all credentials received -> commit and signal WiFi task
