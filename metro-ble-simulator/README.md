# reMetro BLE Peripheral Simulator

A Rust-based BLE peripheral that simulates the ESP32's GATT service for testing the Flutter app without hardware.

## ⚠️ Note on macOS BLE

The `bluer` library used here is **Linux-only**. For macOS testing, you have these options:

### Option 1: Use Real iOS/Android Device (Recommended)
The easiest approach is to test on a real mobile device:

```bash
cd ../remetro_app
flutter pub get
flutter run  # Select your connected iOS/Android device
```

### Option 2: Linux VM or Computer
Run this simulator on a Linux machine with Bluetooth:

```bash
cargo run
```

### Option 3: Create macOS-Specific Simulator
We could create a macOS version using Core Bluetooth (Swift/Objective-C) but that's more complex.

### Option 4: Web Bluetooth (Limited)
Chrome supports Web Bluetooth API with some limitations. We could create a web-based test interface.

## Usage (Linux only)

1. Make sure Bluetooth is enabled
2. Run the simulator:
   ```bash
   cargo run
   ```
3. Open the Flutter app and scan for "reMetro-TEST"
4. Connect and send credentials
5. Watch the terminal for received data

## Architecture

This simulator creates a BLE peripheral with the same GATT service as the ESP32:

- **Service UUID:** `0000ff10-0000-1000-8000-00805f9b34fb`
- **SSID Characteristic:** Write
- **Password Characteristic:** Write
- **Station Characteristic:** Write
- **Status Characteristic:** Read/Notify

When credentials are received, it prints them to the console and simulates a successful connection.
