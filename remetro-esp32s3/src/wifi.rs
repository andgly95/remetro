//! WiFi Connection Management
//!
//! This module handles connecting to WiFi using credentials
//! obtained from BLE provisioning or stored in NVS.

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{
    AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi,
};
use esp_idf_svc::sys::EspError;

use crate::provisioning::{update_status, ProvisioningConfig, ProvisioningStatus};

/// WiFi connection timeout in seconds
const WIFI_CONNECT_TIMEOUT_SECS: u64 = 30;

/// WiFi Manager for handling connections
pub struct WifiManager<'a> {
    wifi: BlockingWifi<EspWifi<'a>>,
}

impl<'a> WifiManager<'a> {
    /// Create a new WiFi manager
    pub fn new(
        modem: Modem,
        sysloop: EspSystemEventLoop,
        nvs: Option<EspDefaultNvsPartition>,
    ) -> Result<Self, EspError> {
        let wifi = EspWifi::new(modem, sysloop.clone(), nvs)?;
        let wifi = BlockingWifi::wrap(wifi, sysloop)?;
        Ok(Self { wifi })
    }

    /// Connect to WiFi using provided credentials
    pub fn connect(&mut self, config: &ProvisioningConfig) -> Result<(), EspError> {
        log::info!("Attempting to connect to WiFi: {}", config.ssid);
        update_status(ProvisioningStatus::Connecting);

        // Configure WiFi as station (client)
        let wifi_config = Configuration::Client(ClientConfiguration {
            ssid: config.ssid.as_str().try_into().unwrap_or_default(),
            password: config.password.as_str().try_into().unwrap_or_default(),
            auth_method: AuthMethod::WPA2Personal,
            ..Default::default()
        });

        self.wifi.set_configuration(&wifi_config)?;
        self.wifi.start()?;

        match self.wifi.connect() {
            Ok(_) => {
                log::info!("WiFi connected!");
                self.wifi.wait_netif_up()?;

                // Get IP info
                if let Ok(ip_info) = self.wifi.wifi().sta_netif().get_ip_info() {
                    log::info!("IP Address: {}", ip_info.ip);
                }

                update_status(ProvisioningStatus::Connected);
                Ok(())
            }
            Err(e) => {
                log::error!("WiFi connection failed: {:?}", e);
                update_status(ProvisioningStatus::Failed);
                Err(e)
            }
        }
    }

    /// Disconnect from WiFi
    pub fn disconnect(&mut self) -> Result<(), EspError> {
        self.wifi.disconnect()?;
        update_status(ProvisioningStatus::NotProvisioned);
        Ok(())
    }

    /// Check if currently connected
    pub fn is_connected(&self) -> bool {
        self.wifi.is_connected().unwrap_or(false)
    }

    /// Get the underlying EspWifi for advanced operations
    pub fn inner(&mut self) -> &mut BlockingWifi<EspWifi<'a>> {
        &mut self.wifi
    }
}

/// Scan for available WiFi networks
/// Returns a list of (SSID, signal strength) tuples
pub fn scan_networks(wifi: &mut WifiManager) -> Result<Vec<(String, i8)>, EspError> {
    wifi.wifi.start()?;

    let networks = wifi.wifi.scan()?;

    let mut results: Vec<(String, i8)> = networks
        .into_iter()
        .map(|ap| (ap.ssid.to_string(), ap.signal_strength))
        .collect();

    // Sort by signal strength (strongest first)
    results.sort_by(|a, b| b.1.cmp(&a.1));

    // Remove duplicates
    results.dedup_by(|a, b| a.0 == b.0);

    Ok(results)
}
