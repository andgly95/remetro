use bluer::{
    Adapter, AdapterEvent, Address,
    adv::Advertisement,
    gatt::local::{
        Application, ApplicationHandle, Characteristic, CharacteristicRead, CharacteristicWrite,
        CharacteristicWriteMethod, Service,
    },
};
use std::sync::{Arc, Mutex};
use tokio::time::{sleep, Duration};
use uuid::Uuid;

// UUIDs matching the ESP32 implementation
const PROVISIONING_SERVICE_UUID: Uuid = Uuid::from_u128(0x0000ff10_0000_1000_8000_00805f9b34fb);
const SSID_CHAR_UUID: Uuid = Uuid::from_u128(0x0000ff11_0000_1000_8000_00805f9b34fb);
const PASSWORD_CHAR_UUID: Uuid = Uuid::from_u128(0x0000ff12_0000_1000_8000_00805f9b34fb);
const STATION_CHAR_UUID: Uuid = Uuid::from_u128(0x0000ff13_0000_1000_8000_00805f9b34fb);
const STATUS_CHAR_UUID: Uuid = Uuid::from_u128(0x0000ff14_0000_1000_8000_00805f9b34fb);

// Provisioning state
#[derive(Debug, Clone)]
struct ProvisioningData {
    ssid: String,
    password: String,
    station_code: String,
    status: u8,
}

impl ProvisioningData {
    fn new() -> Self {
        Self {
            ssid: String::new(),
            password: String::new(),
            station_code: String::new(),
            status: 0, // Idle
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚇 reMetro BLE Peripheral Simulator");
    println!("====================================\n");

    // Get Bluetooth adapter
    let session = bluer::Session::new().await?;
    let adapter = session.default_adapter().await?;
    adapter.set_powered(true).await?;

    println!("✓ Bluetooth adapter: {}", adapter.name());
    println!("✓ Address: {}\n", adapter.address().await?);

    // Shared state for provisioning data
    let prov_data = Arc::new(Mutex::new(ProvisioningData::new()));

    // Create GATT application
    let app = create_gatt_application(prov_data.clone())?;

    // Register GATT application
    println!("📡 Registering GATT service...");
    let app_handle = adapter.serve_gatt_application(app).await?;
    println!("✓ GATT service registered\n");

    // Start advertising
    println!("📢 Starting BLE advertising as 'reMetro-TEST'...");
    let le_advertisement = Advertisement {
        service_uuids: vec![PROVISIONING_SERVICE_UUID].into_iter().collect(),
        discoverable: Some(true),
        local_name: Some("reMetro-TEST".to_string()),
        ..Default::default()
    };

    let adv_handle = adapter.advertise(le_advertisement).await?;
    println!("✓ Advertising started\n");

    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  Simulator is running!                                   ║");
    println!("║                                                          ║");
    println!("║  Open your Flutter app and scan for 'reMetro-TEST'      ║");
    println!("║  Connect and send WiFi credentials to test!             ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");

    // Monitor state changes
    tokio::spawn({
        let prov_data = prov_data.clone();
        async move {
            loop {
                sleep(Duration::from_secs(2)).await;
                let data = prov_data.lock().unwrap();
                if !data.ssid.is_empty() {
                    println!("\n📥 Received credentials:");
                    println!("   SSID: {}", data.ssid);
                    println!("   Password: {}", "*".repeat(data.password.len()));
                    println!("   Station: {}", data.station_code);
                    println!("   Status: {}", status_to_string(data.status));
                }
            }
        }
    });

    // Keep running
    println!("Press Ctrl+C to stop...\n");
    tokio::signal::ctrl_c().await?;

    println!("\n🛑 Stopping simulator...");
    drop(adv_handle);
    drop(app_handle);

    Ok(())
}

fn create_gatt_application(
    prov_data: Arc<Mutex<ProvisioningData>>,
) -> Result<Application, Box<dyn std::error::Error>> {
    // SSID characteristic
    let ssid_data = prov_data.clone();
    let ssid_char = Characteristic {
        uuid: SSID_CHAR_UUID,
        write: Some(CharacteristicWrite {
            write: true,
            write_without_response: true,
            method: CharacteristicWriteMethod::Fun(Box::new(move |new_value, _| {
                let ssid = String::from_utf8_lossy(&new_value).to_string();
                println!("✉️  Received SSID: {}", ssid);
                let mut data = ssid_data.lock().unwrap();
                data.ssid = ssid;
                data.status = 1; // Receiving config
                Ok(())
            })),
            ..Default::default()
        }),
        ..Default::default()
    };

    // Password characteristic
    let password_data = prov_data.clone();
    let password_char = Characteristic {
        uuid: PASSWORD_CHAR_UUID,
        write: Some(CharacteristicWrite {
            write: true,
            write_without_response: true,
            method: CharacteristicWriteMethod::Fun(Box::new(move |new_value, _| {
                let password = String::from_utf8_lossy(&new_value).to_string();
                println!("🔑 Received password: {} characters", password.len());
                let mut data = password_data.lock().unwrap();
                data.password = password;
                Ok(())
            })),
            ..Default::default()
        }),
        ..Default::default()
    };

    // Station code characteristic
    let station_data = prov_data.clone();
    let station_char = Characteristic {
        uuid: STATION_CHAR_UUID,
        write: Some(CharacteristicWrite {
            write: true,
            write_without_response: true,
            method: CharacteristicWriteMethod::Fun(Box::new(move |new_value, _| {
                let station = String::from_utf8_lossy(&new_value).to_string();
                println!("🚉 Received station code: {}", station);
                let mut data = station_data.lock().unwrap();
                data.station_code = station;
                data.status = 3; // Connected
                println!("\n✅ Provisioning complete! Would now connect to WiFi and fetch data.\n");
                Ok(())
            })),
            ..Default::default()
        }),
        ..Default::default()
    };

    // Status characteristic
    let status_data = prov_data.clone();
    let status_char = Characteristic {
        uuid: STATUS_CHAR_UUID,
        read: Some(CharacteristicRead {
            read: true,
            fun: Box::new(move |_| {
                let data = status_data.lock().unwrap();
                Box::pin(async move { Ok(vec![data.status]) })
            }),
            ..Default::default()
        }),
        notify: Some(Default::default()),
        ..Default::default()
    };

    // Create service
    let service = Service {
        uuid: PROVISIONING_SERVICE_UUID,
        primary: true,
        characteristics: vec![ssid_char, password_char, station_char, status_char],
        ..Default::default()
    };

    Ok(Application {
        services: vec![service],
        ..Default::default()
    })
}

fn status_to_string(status: u8) -> &'static str {
    match status {
        0 => "Idle",
        1 => "Receiving Config",
        2 => "Connecting WiFi",
        3 => "Connected",
        4 => "Failed",
        _ => "Unknown",
    }
}
