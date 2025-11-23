//! reMetro ESP32-S3 Firmware
//!
//! This firmware drives the reMetro WMATA Metro display emulator.
//! It supports:
//! - BLE provisioning for WiFi credentials
//! - NVS storage for persistent configuration
//! - WiFi connectivity for WMATA API access
//! - HUB75 LED matrix display output

mod ble;
mod provisioning;
mod wifi;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;

use crate::provisioning::{NvsStorage, ProvisioningStatus};
use crate::wifi::WifiManager;

fn main() {
    // It is necessary to call this function once. Otherwise, some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("reMetro ESP32-S3 starting...");

    // Initialize peripherals
    let peripherals = Peripherals::take().expect("Failed to take peripherals");
    let sysloop = EspSystemEventLoop::take().expect("Failed to take event loop");
    let nvs_partition = EspDefaultNvsPartition::take().expect("Failed to take NVS partition");

    // Initialize NVS storage for credentials
    let mut nvs_storage = NvsStorage::new(nvs_partition.clone())
        .expect("Failed to initialize NVS storage");

    // Check for stored credentials
    match nvs_storage.load_config() {
        Ok(Some(config)) => {
            log::info!("Found stored credentials for SSID: {}", config.ssid);
            provisioning::update_credentials(
                config.ssid.clone(),
                config.password.clone(),
                config.station_code.clone(),
            );

            // Try to connect to WiFi
            match WifiManager::new(peripherals.modem, sysloop.clone(), Some(nvs_partition.clone())) {
                Ok(mut wifi_manager) => {
                    if let Err(e) = wifi_manager.connect(&config) {
                        log::error!("WiFi connection failed: {:?}", e);
                        log::info!("Starting BLE provisioning mode...");
                        // TODO: Start BLE provisioning
                    } else {
                        log::info!("WiFi connected successfully!");
                        // TODO: Start WMATA API polling
                    }
                }
                Err(e) => {
                    log::error!("Failed to create WiFi manager: {:?}", e);
                }
            }
        }
        Ok(None) => {
            log::info!("No stored credentials found");
            log::info!("Starting BLE provisioning mode...");
            // TODO: Start BLE provisioning
            // For now, the BLE GATT server setup requires additional implementation
            // using esp-idf-svc's Bluetooth APIs
        }
        Err(e) => {
            log::error!("Failed to load config from NVS: {:?}", e);
        }
    }

    // Main loop
    loop {
        let status = provisioning::get_status();
        match status {
            ProvisioningStatus::Connected => {
                // TODO: Poll WMATA API and update display
                log::info!("Connected - would fetch train data here");
            }
            ProvisioningStatus::NotProvisioned => {
                // Waiting for BLE provisioning
                log::debug!("Waiting for BLE provisioning...");
            }
            ProvisioningStatus::Connecting => {
                log::debug!("Connecting to WiFi...");
            }
            ProvisioningStatus::Failed => {
                log::warn!("Connection failed, waiting for retry or re-provisioning");
            }
        }

        // Sleep to avoid busy loop
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
}
