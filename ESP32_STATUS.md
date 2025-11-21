# ESP32 Firmware Implementation Status

## ✅ What's Working

The ESP32 firmware now **compiles successfully**! Here's what's been implemented:

### 1. Project Structure
```
metro-esp32/src/
├── main.rs              - Entry point, display rendering
├── provisioning.rs      - State management for WiFi credentials
├── ble_service.rs       - BLE GATT service UUIDs
├── ble_task.rs          - BLE advertising task (placeholder)
└── wifi_task.rs         - WiFi connection task (placeholder)
```

### 2. Provisioning Module (`provisioning.rs`)
- ✅ `ProvisioningConfig` struct for storing SSID, password, station code
- ✅ `ProvisioningStatus` enum for tracking state
- ✅ `ProvisioningState` with thread-safe access
- ✅ Global `PROVISIONING_STATE` static
- ✅ NVS storage interface (needs implementation)

### 3. BLE Service (`ble_service.rs`)
- ✅ Service and characteristic UUIDs defined
- ✅ Matches Flutter app expectations
- ⚠️ GATT service building needs trouble-host 0.5.0 API implementation

### 4. Tasks Structure
- ✅ BLE task framework (`ble_task.rs`)
- ✅ WiFi task framework (`wifi_task.rs`)
- ✅ Clear TODOs for actual implementation

### 5. Compilation
- ✅ All code compiles with ESP Rust toolchain
- ✅ Dependencies resolved
- ✅ Only warnings about unused code (expected)

## ⚠️ What Needs Implementation

### Priority 1: BLE GATT Server

**File:** `metro-esp32/src/ble_task.rs`

The `trouble-host` library API changed significantly. Need to:

1. **Review Examples:**
   - Visit: https://github.com/embassy-rs/trouble/tree/main/examples
   - Look at GATT server examples
   - Understand current API pattern

2. **Implement Advertising:**
   ```rust
   // Advertise as "reMetro-XXXX" where XXXX is from MAC address
   // Set service UUID
   // Wait for connection
   ```

3. **Handle GATT Writes:**
   ```rust
   // When SSID written → store in PROVISIONING_STATE
   // When password written → store in PROVISIONING_STATE
   // When station written → store and trigger save to NVS
   // Update status characteristic
   ```

**Estimated Time:** 2-3 hours (includes researching trouble-host API)

### Priority 2: NVS Storage

**File:** `metro-esp32/src/provisioning.rs` (functions at bottom)

Currently using `esp-storage` which only does raw flash. Better options:

**Option A: Use esp-idf-svc (Recommended)**
```toml
# Add to Cargo.toml
esp-idf-svc = { version = "0.50", features = ["esp32s3"] }
```

```rust
// Implement save/load functions
use esp_idf_svc::nvs::*;

pub fn save_to_nvs(config: &ProvisioningConfig) -> Result<()> {
    let nvs = EspDefaultNvsPartition::take()?;
    let mut storage = EspNvs::new(nvs, "remetro", true)?;

    storage.set_str("ssid", &config.ssid)?;
    storage.set_str("pass", &config.password)?;
    storage.set_str("station", &config.station_code)?;

    Ok(())
}
```

**Option B: Keep Current Approach**
- Use `esp-storage` raw flash operations
- Implement simple key-value serialization
- Less robust but no new dependencies

**Estimated Time:** 1-2 hours

### Priority 3: WiFi Connection

**File:** `metro-esp32/src/wifi_task.rs`

The `esp-radio` crate is already included. Need to:

1. **Use WiFi Controller:**
   ```rust
   // main.rs already creates wifi_controller
   // Pass it to wifi_task or make it static
   ```

2. **Implement Connection Logic:**
   ```rust
   pub async fn wifi_task(wifi_controller: WifiController) {
       loop {
           // Check for credentials in NVS
           if let Some(creds) = load_credentials() {
               // Try to connect
               match connect(&wifi_controller, &creds).await {
                   Ok(_) => {
                       // Connected! Start train data fetcher
                   }
                   Err(_) => {
                       // Failed - start BLE provisioning
                   }
               }
           }

           // Wait and retry
           Timer::after(Duration::from_secs(30)).await;
       }
   }
   ```

**Estimated Time:** 2 hours

### Priority 4: WMATA API Integration

**New File:** `metro-esp32/src/train_data_task.rs`

After WiFi connects, fetch live train data:

1. **HTTP Client:**
   ```rust
   // Use smoltcp for TCP
   // Or add embedded-svc for HTTP
   ```

2. **API Calls:**
   ```
   GET https://api.wmata.com/StationPrediction.svc/json/GetPrediction/{StationCode}
   Header: api_key: YOUR_KEY
   ```

3. **Parse JSON:**
   ```rust
   // Use serde_json or manual parsing
   // Extract: Line, Cars, Destination, Minutes
   ```

4. **Update Display:**
   ```rust
   // Update TrainPredictions struct
   // Re-render to HUB75 display
   ```

**Estimated Time:** 3-4 hours

## 🚀 Quick Start Guide

### Build the Firmware

```bash
# Set up environment (do this every time you open a new terminal)
. ~/export-esp.sh

# Build
cd metro-esp32
cargo build --release

# Flash to ESP32-S3 (when hardware is ready)
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/metro-esp32
```

### Development Workflow

1. **Edit Code:** Make changes to source files
2. **Check:** `cargo check` - Fast compilation check
3. **Build:** `cargo build` - Full build
4. **Flash:** Use `espflash` when ready to test on hardware

### Current Display Functionality

The existing code in `main.rs` already:
- ✅ Initializes HUB75 LED display
- ✅ Renders Metro font
- ✅ Shows sample train predictions
- ✅ Updates display continuously

What's needed:
- Replace sample data with live API data
- Trigger updates based on WiFi connection

## 📋 Recommended Implementation Order

### Phase 1: Get BLE Working (3-4 hours)
1. Research trouble-host 0.5.0 API
2. Implement `ble_task.rs` advertising and GATT
3. Test with Flutter app - should see "reMetro-XXXX" device
4. Verify can send credentials from app

### Phase 2: Add Persistence (1-2 hours)
1. Implement NVS storage functions
2. Save credentials when received via BLE
3. Load credentials on boot
4. Test persistence across reboots

### Phase 3: Connect WiFi (2 hours)
1. Implement `wifi_task.rs` connection logic
2. Use saved credentials to connect
3. Handle connection failures
4. Test with your home WiFi

### Phase 4: Fetch Train Data (3-4 hours)
1. Get WMATA API key from developer.wmata.com
2. Implement HTTP client
3. Parse JSON responses
4. Update display with real data
5. Test end-to-end!

**Total Estimated Time:** 9-12 hours of focused work

## 🎯 Testing Strategy

### Without Hardware
- ✅ Code compiles - can verify logic
- ✅ Flutter app works - can test BLE from mobile side
- ❌ Can't test actual BLE/WiFi without ESP32

### With ESP32-S3 Hardware
1. **Phase 1 Test:**
   - Flash firmware
   - Open Flutter app
   - Should see device advertising
   - Send credentials
   - Monitor serial output

2. **Phase 2 Test:**
   - Send credentials via BLE
   - Reboot ESP32
   - Check if it remembers credentials (serial output)

3. **Phase 3 Test:**
   - Provision with real WiFi
   - Watch serial output for connection
   - Verify IP address assigned

4. **Phase 4 Test:**
   - Watch display for live train data
   - Verify updates every 30-60 seconds
   - Check different stations

## 📚 Resources

- **trouble-host:** https://github.com/embassy-rs/trouble
- **ESP-RS Book:** https://esp-rs.github.io/book/
- **WMATA API:** https://developer.wmata.com/
- **embassy-rs:** https://embassy.dev/
- **ESP32-S3 Docs:** https://docs.espressif.com/projects/esp-idf/en/latest/esp32s3/

## 🤝 Getting Help

If you get stuck:
1. Check the examples in the trouble-host repo
2. Look at esp-rs-hal examples
3. Ask in the esp-rs Matrix chat: https://matrix.to/#/#esp-rs:matrix.org
4. ESP32 forum: https://esp32.com/

## 🎉 Next Session Goals

Pick one:
- **Option A:** Tackle BLE GATT implementation (most important)
- **Option B:** Add NVS storage (enables persistence)
- **Option C:** Test with actual ESP32 hardware (if you have it)

The foundation is solid - these are just the final integration steps!
