use crate::ble_service::*;
use crate::provisioning::*;
use embassy_time::{Duration, Timer};
use trouble_host::prelude::*;

/// BLE advertising interval
const ADV_INTERVAL_MS: u64 = 100;

/// BLE task that handles advertising and GATT server
#[embassy_executor::task]
pub async fn ble_task(
    mut ble: BleHost<'static>,
    server: GattServer<'static>,
) {
    // Get device MAC address for unique name
    let mac = [0x00, 0x11, 0x22, 0x33, 0x44, 0x55]; // TODO: Get from hardware

    // Format device name as "reMetro-XXXX"
    let mut device_name = heapless::String::<16>::new();
    let _ = core::fmt::write(
        &mut device_name,
        format_args!("reMetro-{:02X}{:02X}", mac[4], mac[5]),
    );

    // Set up advertising data
    let mut adv_data = heapless::Vec::<u8, 31>::new();

    // Flags
    let _ = adv_data.extend_from_slice(&[
        0x02, // Length
        0x01, // Flags type
        0x06, // General discoverable, BR/EDR not supported
    ]);

    // Complete local name
    let name_bytes = device_name.as_bytes();
    let _ = adv_data.push((name_bytes.len() + 1) as u8);
    let _ = adv_data.push(0x09); // Complete local name type
    let _ = adv_data.extend_from_slice(name_bytes);

    // Start advertising
    let adv_params = AdvertisingParameters {
        interval_min: ADV_INTERVAL_MS,
        interval_max: ADV_INTERVAL_MS,
        ..Default::default()
    };

    loop {
        // Advertise and wait for connection
        match ble.advertise(&adv_params, &adv_data).await {
            Ok(connection) => {
                esp_println::println!("BLE connected");

                // Update status
                critical_section::with(|cs| {
                    let state = PROVISIONING_STATE.borrow(cs);
                    state.set_status(ProvisioningStatus::ReceivingConfig);
                });

                // Handle GATT events
                let result = handle_gatt_connection(connection, &server).await;

                esp_println::println!("BLE disconnected: {:?}", result);

                // Small delay before re-advertising
                Timer::after(Duration::from_millis(100)).await;
            }
            Err(e) => {
                esp_println::println!("Advertising error: {:?}", e);
                Timer::after(Duration::from_secs(1)).await;
            }
        }
    }
}

/// Handle a BLE connection and GATT events
async fn handle_gatt_connection(
    mut connection: Connection<'_>,
    server: &GattServer<'_>,
) -> Result<(), Error> {
    loop {
        match connection.next().await {
            ConnectionEvent::Disconnected { reason } => {
                esp_println::println!("Disconnected: {:?}", reason);
                return Ok(());
            }
            ConnectionEvent::GattWrite { handle, data } => {
                // Handle GATT write events
                critical_section::with(|cs| {
                    let state = PROVISIONING_STATE.borrow(cs);

                    // Check which characteristic was written
                    if handle == server.ssid_handle() {
                        esp_println::println!("Received SSID");
                        state.set_ssid(data);
                    } else if handle == server.password_handle() {
                        esp_println::println!("Received password");
                        state.set_password(data);
                    } else if handle == server.station_handle() {
                        esp_println::println!("Received station code");
                        state.set_station_code(data);

                        // Station code is the last piece - trigger provisioning
                        let config = state.get_config();
                        if config.is_valid() {
                            esp_println::println!("Provisioning complete, saving to NVS");
                            let _ = state.save_to_nvs();
                            PROVISIONING_COMPLETE.signal(());
                        }
                    }
                });
            }
            ConnectionEvent::GattRead { handle, offset } => {
                // Handle GATT read events
                if handle == server.status_handle() {
                    critical_section::with(|cs| {
                        let state = PROVISIONING_STATE.borrow(cs);
                        let status = state.get_status();
                        let data = [status.as_u8()];
                        let _ = connection.gatt_notify(handle, &data);
                    });
                }
            }
            _ => {}
        }
    }
}
