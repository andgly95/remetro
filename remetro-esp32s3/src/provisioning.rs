//! WiFi Provisioning Configuration and NVS Storage
//!
//! This module handles storing and retrieving WiFi credentials
//! and Metro station configuration from NVS (Non-Volatile Storage).

use esp_idf_svc::nvs::{EspNvs, EspNvsPartition, NvsDefault};
use std::sync::Mutex;

const NVS_NAMESPACE: &str = "remetro";

/// WiFi and station configuration
#[derive(Debug, Clone, Default)]
pub struct ProvisioningConfig {
    pub ssid: String,
    pub password: String,
    pub station_code: String,
}

/// Current provisioning status
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProvisioningStatus {
    /// No credentials stored, need BLE provisioning
    NotProvisioned,
    /// Credentials stored, attempting to connect
    Connecting,
    /// Successfully connected to WiFi
    Connected,
    /// Connection failed, may need re-provisioning
    Failed,
}

impl Default for ProvisioningStatus {
    fn default() -> Self {
        Self::NotProvisioned
    }
}

/// Global provisioning state
pub struct ProvisioningState {
    pub config: ProvisioningConfig,
    pub status: ProvisioningStatus,
}

impl Default for ProvisioningState {
    fn default() -> Self {
        Self {
            config: ProvisioningConfig::default(),
            status: ProvisioningStatus::NotProvisioned,
        }
    }
}

/// Thread-safe global provisioning state
pub static PROVISIONING_STATE: Mutex<ProvisioningState> = Mutex::new(ProvisioningState {
    config: ProvisioningConfig {
        ssid: String::new(),
        password: String::new(),
        station_code: String::new(),
    },
    status: ProvisioningStatus::NotProvisioned,
});

/// NVS Storage Manager for provisioning data
pub struct NvsStorage {
    nvs: EspNvs<NvsDefault>,
}

impl NvsStorage {
    /// Create a new NVS storage instance
    pub fn new(nvs_partition: EspNvsPartition<NvsDefault>) -> Result<Self, esp_idf_svc::sys::EspError> {
        let nvs = EspNvs::new(nvs_partition, NVS_NAMESPACE, true)?;
        Ok(Self { nvs })
    }

    /// Save provisioning configuration to NVS
    pub fn save_config(&mut self, config: &ProvisioningConfig) -> Result<(), esp_idf_svc::sys::EspError> {
        self.nvs.set_str("ssid", &config.ssid)?;
        self.nvs.set_str("password", &config.password)?;
        self.nvs.set_str("station", &config.station_code)?;
        log::info!("Saved provisioning config to NVS");
        Ok(())
    }

    /// Load provisioning configuration from NVS
    pub fn load_config(&self) -> Result<Option<ProvisioningConfig>, esp_idf_svc::sys::EspError> {
        let mut ssid_buf = [0u8; 64];
        let mut pass_buf = [0u8; 64];
        let mut station_buf = [0u8; 16];

        let ssid = match self.nvs.get_str("ssid", &mut ssid_buf)? {
            Some(s) => s.to_string(),
            None => return Ok(None),
        };

        let password = match self.nvs.get_str("password", &mut pass_buf)? {
            Some(s) => s.to_string(),
            None => return Ok(None),
        };

        let station_code = match self.nvs.get_str("station", &mut station_buf)? {
            Some(s) => s.to_string(),
            None => String::new(), // Station code is optional
        };

        Ok(Some(ProvisioningConfig {
            ssid,
            password,
            station_code,
        }))
    }

    /// Clear all stored provisioning data
    pub fn clear(&mut self) -> Result<(), esp_idf_svc::sys::EspError> {
        let _ = self.nvs.remove("ssid");
        let _ = self.nvs.remove("password");
        let _ = self.nvs.remove("station");
        log::info!("Cleared provisioning data from NVS");
        Ok(())
    }
}

/// Update global provisioning state
pub fn update_status(status: ProvisioningStatus) {
    if let Ok(mut state) = PROVISIONING_STATE.lock() {
        state.status = status;
    }
}

/// Update credentials in global state
pub fn update_credentials(ssid: String, password: String, station_code: String) {
    if let Ok(mut state) = PROVISIONING_STATE.lock() {
        state.config.ssid = ssid;
        state.config.password = password;
        state.config.station_code = station_code;
    }
}

/// Get current status
pub fn get_status() -> ProvisioningStatus {
    PROVISIONING_STATE
        .lock()
        .map(|s| s.status)
        .unwrap_or(ProvisioningStatus::NotProvisioned)
}

/// Get current config (cloned)
pub fn get_config() -> Option<ProvisioningConfig> {
    PROVISIONING_STATE
        .lock()
        .ok()
        .map(|s| s.config.clone())
}
