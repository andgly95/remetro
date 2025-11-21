// WiFi Connection Task
//
// This task handles connecting to WiFi using credentials from provisioning

use crate::provisioning::*;
use embassy_time::{Duration, Timer};

/// WiFi connection task
///
/// This task:
/// 1. Checks if credentials exist in NVS on boot
/// 2. If yes, attempts to connect to WiFi
/// 3. If connection fails, starts BLE provisioning
/// 4. After successful provisioning, connects to WiFi
/// 5. Once connected, signals other tasks (train data fetcher)
///
/// TODO: Implement actual WiFi connection logic
/// The esp-radio crate provides WiFi functionality, but needs proper setup
#[embassy_executor::task]
pub async fn wifi_task() {
    esp_println::println!("WiFi task started");

    loop {
        // TODO: Check for saved credentials in NVS
        // let credentials = load_credentials_from_nvs();

        // TODO: If credentials exist, try to connect
        // if let Some(creds) = credentials {
        //     match connect_wifi(&creds.ssid, &creds.password).await {
        //         Ok(_) => {
        //             // Successfully connected!
        //             // Signal that we're online
        //             // Start train data fetching
        //         }
        //         Err(_) => {
        //             // Connection failed, clear bad credentials
        //             // Start BLE provisioning
        //         }
        //     }
        // }

        // For now, just report status
        esp_println::println!("WiFi task running - waiting for credentials");

        // Wait before checking again
        Timer::after(Duration::from_secs(30)).await;
    }
}

// TODO: Implement WiFi connection function
// async fn connect_wifi(ssid: &str, password: &str) -> Result<(), WifiError> {
//     // Use esp-radio WiFi controller to connect
//     // Set SSID and password
//     // Wait for connection
//     // Return Ok if connected, Err if failed
// }

// TODO: Implement NVS credential loading
// fn load_credentials_from_nvs() -> Option<ProvisioningConfig> {
//     // Open NVS partition
//     // Read SSID, password, station code
//     // Return Some(config) if found, None if not
// }

// TODO: Implement NVS credential saving
// fn save_credentials_to_nvs(config: &ProvisioningConfig) -> Result<(), NvsError> {
//     // Open NVS partition
//     // Write SSID, password, station code
//     // Commit changes
// }
