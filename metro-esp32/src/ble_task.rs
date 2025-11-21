// BLE Task for advertising and handling provisioning
//
// TODO: This module needs to be implemented with the correct trouble-host 0.5.0 API
// The code below is a placeholder showing the intended structure

use crate::provisioning::*;

// Placeholder BLE task
// TODO: Implement with actual trouble-host 0.5.0 API
//
// What needs to happen:
// 1. Start BLE advertising as "reMetro-XXXX" (use MAC address)
// 2. Wait for connection
// 3. Handle GATT write events:
//    - SSID → store in PROVISIONING_STATE
//    - Password → store in PROVISIONING_STATE
//    - Station → store in PROVISIONING_STATE, trigger save to NVS
// 4. Update status characteristic
// 5. On disconnect, restart advertising
//
// See trouble-host examples at:
// https://github.com/embassy-rs/trouble/tree/main/examples
//
// The trouble-host 0.5.0 API is significantly different from what was initially assumed.
// Key changes:
// - Connection event handling uses a different pattern
// - GATT characteristic writes come through a different mechanism
// - Advertising setup has changed
//
// This task should be spawned from main.rs once properly implemented

pub async fn ble_provisioning_task() {
    // TODO: Implement BLE advertising and GATT server
    esp_println::println!("BLE provisioning task placeholder - needs implementation");

    // For now, just loop indefinitely
    loop {
        embassy_time::Timer::after(embassy_time::Duration::from_secs(10)).await;
    }
}
