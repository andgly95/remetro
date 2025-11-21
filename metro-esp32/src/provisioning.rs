use core::cell::RefCell;
use critical_section::Mutex;
use esp_storage::{FlashStorage, FlashStorageError};

/// Maximum length for SSID (WiFi standard)
const MAX_SSID_LEN: usize = 32;
/// Maximum length for WiFi password
const MAX_PASSWORD_LEN: usize = 64;
/// Maximum length for station code (e.g., "A01")
const MAX_STATION_CODE_LEN: usize = 8;

/// NVS storage keys
const NVS_SSID_KEY: &str = "wifi_ssid";
const NVS_PASSWORD_KEY: &str = "wifi_pass";
const NVS_STATION_KEY: &str = "station";

/// WiFi provisioning configuration
#[derive(Debug, Clone)]
pub struct ProvisioningConfig {
    pub ssid: heapless::String<MAX_SSID_LEN>,
    pub password: heapless::String<MAX_PASSWORD_LEN>,
    pub station_code: heapless::String<MAX_STATION_CODE_LEN>,
}

impl ProvisioningConfig {
    pub const fn new() -> Self {
        Self {
            ssid: heapless::String::new(),
            password: heapless::String::new(),
            station_code: heapless::String::new(),
        }
    }

    /// Check if configuration is valid (has SSID at minimum)
    pub fn is_valid(&self) -> bool {
        !self.ssid.is_empty()
    }
}

/// Provisioning status
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProvisioningStatus {
    Idle,
    ReceivingConfig,
    ConnectingWiFi,
    Connected,
    Failed,
}

impl ProvisioningStatus {
    pub fn as_u8(&self) -> u8 {
        match self {
            Self::Idle => 0,
            Self::ReceivingConfig => 1,
            Self::ConnectingWiFi => 2,
            Self::Connected => 3,
            Self::Failed => 4,
        }
    }
}

/// Global provisioning state
pub struct ProvisioningState {
    config: RefCell<ProvisioningConfig>,
    status: RefCell<ProvisioningStatus>,
}

impl ProvisioningState {
    pub const fn new() -> Self {
        Self {
            config: RefCell::new(ProvisioningConfig::new()),
            status: RefCell::new(ProvisioningStatus::Idle),
        }
    }

    pub fn set_ssid(&self, ssid: &[u8]) {
        critical_section::with(|_cs| {
            let mut config = self.config.borrow_mut();
            config.ssid.clear();
            if let Ok(s) = core::str::from_utf8(ssid) {
                let _ = config.ssid.push_str(s);
            }
        });
    }

    pub fn set_password(&self, password: &[u8]) {
        critical_section::with(|_cs| {
            let mut config = self.config.borrow_mut();
            config.password.clear();
            if let Ok(s) = core::str::from_utf8(password) {
                let _ = config.password.push_str(s);
            }
        });
    }

    pub fn set_station_code(&self, station_code: &[u8]) {
        critical_section::with(|_cs| {
            let mut config = self.config.borrow_mut();
            config.station_code.clear();
            if let Ok(s) = core::str::from_utf8(station_code) {
                let _ = config.station_code.push_str(s);
            }
        });
    }

    pub fn get_config(&self) -> ProvisioningConfig {
        critical_section::with(|_cs| self.config.borrow().clone())
    }

    pub fn set_status(&self, status: ProvisioningStatus) {
        critical_section::with(|_cs| {
            *self.status.borrow_mut() = status;
        });
    }

    pub fn get_status(&self) -> ProvisioningStatus {
        critical_section::with(|_cs| *self.status.borrow())
    }

    /// Save configuration to NVS
    pub fn save_to_nvs(&self) -> Result<(), FlashStorageError> {
        let config = self.get_config();

        // Note: esp-storage doesn't support NVS directly, we'll use raw flash
        // In a production implementation, you'd want to use esp-idf-svc's nvs module
        // For now, this is a placeholder

        Ok(())
    }

    /// Load configuration from NVS
    pub fn load_from_nvs(&self) -> Result<(), FlashStorageError> {
        // Placeholder for NVS loading
        Ok(())
    }
}

pub static PROVISIONING_STATE: Mutex<ProvisioningState> = Mutex::new(ProvisioningState::new());
