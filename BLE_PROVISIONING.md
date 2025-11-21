# BLE Provisioning Implementation Guide

This document describes the BLE WiFi provisioning system for reMetro.

## Overview

The provisioning system consists of two parts:
1. **ESP32 Firmware** - GATT server that receives WiFi credentials
2. **Flutter Mobile App** - BLE client that sends credentials to the device

## Architecture

```
Mobile App (Flutter)
    ↓ BLE
ESP32 GATT Server
    ↓ Store in NVS
WiFi Connection
    ↓ Fetch data
WMATA API
    ↓ Render
HUB75 Display
```

## ESP32 Implementation

### Files Created

1. **metro-esp32/src/provisioning.rs**
   - Provisioning state management
   - NVS storage interface (placeholder)
   - Configuration validation

2. **metro-esp32/src/ble_service.rs**
   - GATT service and characteristic UUIDs
   - Service definition

3. **metro-esp32/src/ble_task.rs**
   - BLE advertising task
   - GATT event handling
   - Credential reception

### GATT Service Specification

**Service UUID:** `0000ff10-0000-1000-8000-00805f9b34fb`

| Characteristic | UUID | Properties | Max Length |
|---------------|------|------------|------------|
| WiFi SSID | `0000ff11...` | Write | 32 bytes |
| WiFi Password | `0000ff12...` | Write | 64 bytes |
| Station Code | `0000ff13...` | Write | 8 bytes |
| Status | `0000ff14...` | Read, Notify | 1 byte |

### Status Codes

- `0` - Idle
- `1` - Receiving config
- `2` - Connecting to WiFi
- `3` - Connected
- `4` - Failed

### What's Implemented

✅ Provisioning state management
✅ GATT service structure
✅ BLE advertising (framework)
✅ Credential receiving (framework)

### What Needs Work

⚠️ **NVS Storage**
The current implementation uses `esp-storage` which only supports raw flash. For production, you should use `esp-idf-svc` crate's NVS module for proper key-value storage.

⚠️ **BLE Task Integration**
The BLE task needs to be properly integrated with `trouble-host`. The current code provides the structure but may need API adjustments.

⚠️ **WiFi Connection**
Add task to connect to WiFi using stored credentials after provisioning.

⚠️ **MAC Address**
Get actual MAC address for unique device naming instead of hardcoded value.

## Flutter App Implementation

### Files Created

1. **lib/main.dart** - App entry point
2. **lib/services/ble_service.dart** - BLE communication logic
3. **lib/screens/scan_screen.dart** - Device discovery UI
4. **lib/screens/provision_screen.dart** - Credential input UI

### Features

✅ BLE scanning with device filtering
✅ Device connection
✅ Credential input validation
✅ GATT characteristic writing
✅ Status feedback
✅ Error handling

### Setup Required

1. **Install Flutter dependencies:**
   ```bash
   cd remetro_app
   flutter pub get
   ```

2. **Android Configuration:**
   Create `android/app/src/main/AndroidManifest.xml` with Bluetooth permissions (see app README)

3. **iOS Configuration:**
   Add Bluetooth usage descriptions to `Info.plist` (see app README)

## Testing Plan

### Phase 1: BLE Communication

1. **Flash ESP32 firmware:**
   ```bash
   cd metro-esp32
   cargo build --release
   espflash flash target/riscv32imc-esp-espidf/release/metro-esp32
   ```

2. **Run Flutter app:**
   ```bash
   cd remetro_app
   flutter run
   ```

3. **Test scanning:**
   - App should discover device as "reMetro-XXXX"
   - Tap to connect

4. **Test provisioning:**
   - Enter test WiFi credentials
   - Enter station code (e.g., "A01")
   - Verify ESP32 receives data via serial logs

### Phase 2: WiFi Connection

1. Add WiFi connection task to ESP32
2. Verify connection with test credentials
3. Test failure cases (wrong password, etc.)

### Phase 3: Integration

1. Implement WMATA API client
2. Fetch real train data
3. Update display with live arrivals

## Next Steps

### Immediate (to get MVP working)

1. **Fix trouble-host integration:**
   - Review trouble-host examples
   - Adjust BLE task API usage
   - Test advertising and connection

2. **Implement real NVS storage:**
   - Add `esp-idf-svc` dependency
   - Use NVS partition for credentials
   - Add persistence across reboots

3. **Add WiFi connection task:**
   ```rust
   #[embassy_executor::task]
   async fn wifi_task() {
       // Load credentials from NVS
       // Connect to WiFi
       // Update status
   }
   ```

4. **Test end-to-end:**
   - Provision via app
   - Verify WiFi connection
   - Check credentials persist after reboot

### Future Enhancements

- [ ] BLE pairing/bonding for security
- [ ] Credential encryption in transit
- [ ] OTA firmware updates via BLE
- [ ] WiFi network scanning from app
- [ ] Station picker UI with autocomplete
- [ ] Multi-language support
- [ ] Dark mode

## Security Considerations

### Current (MVP)

- Credentials sent in plaintext over BLE
- No encryption or authentication
- Suitable for home/personal use only

### Recommended for Production

1. **BLE Pairing:** Require pairing with PIN
2. **Encryption:** Use BLE encryption features
3. **Secure Storage:** Encrypt credentials in NVS
4. **Certificate Pinning:** For WMATA API calls
5. **Never log credentials:** Already implemented

## Troubleshooting

### ESP32 won't advertise

- Check BLE initialization in main.rs
- Verify spawner.spawn() is called
- Check serial output for errors
- Ensure BLE is not disabled in sdkconfig

### App can't find device

- Verify ESP32 is advertising
- Check BLE permissions in app
- Enable location on Android
- Ensure device name starts with "reMetro-"

### Provisioning completes but WiFi doesn't connect

- Check credentials are correctly received
- Verify WiFi is 2.4GHz (ESP32 limitation)
- Check WiFi task is spawned
- Monitor serial output for errors

## Resources

- [trouble-host documentation](https://docs.rs/trouble-host)
- [flutter_blue_plus](https://pub.dev/packages/flutter_blue_plus)
- [esp-idf-svc NVS](https://docs.rs/esp-idf-svc/latest/esp_idf_svc/nvs/)
- [WMATA API](https://developer.wmata.com/)

## Questions?

Feel free to ask about:
- BLE implementation details
- Flutter app features
- Testing procedures
- Security improvements
