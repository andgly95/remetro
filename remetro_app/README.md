## reMetro Mobile App

Flutter app for provisioning WiFi credentials to reMetro devices via Bluetooth Low Energy (BLE).

### Features

- Scan for nearby reMetro devices
- Connect via BLE
- Configure WiFi credentials
- Set Metro station code
- Real-time status updates

### Prerequisites

- Flutter SDK 3.0+
- Android device with BLE support (API 21+) or iOS device (iOS 12+)

### Setup

1. Install Flutter dependencies:
   ```bash
   flutter pub get
   ```

2. Run the app:
   ```bash
   flutter run
   ```

### Platform-Specific Setup

#### Android

Add Bluetooth permissions to `android/app/src/main/AndroidManifest.xml`:

```xml
<uses-permission android:name="android.permission.BLUETOOTH" />
<uses-permission android:name="android.permission.BLUETOOTH_ADMIN" />
<uses-permission android:name="android.permission.BLUETOOTH_SCAN" android:usesPermissionFlags="neverForLocation" />
<uses-permission android:name="android.permission.BLUETOOTH_CONNECT" />
<uses-permission android:name="android.permission.ACCESS_FINE_LOCATION" />
```

Minimum SDK version: 21

#### iOS

Add Bluetooth usage description to `ios/Runner/Info.plist`:

```xml
<key>NSBluetoothAlwaysUsageDescription</key>
<string>This app needs Bluetooth to communicate with your reMetro device</string>
<key>NSBluetoothPeripheralUsageDescription</key>
<string>This app needs Bluetooth to communicate with your reMetro device</string>
```

### Usage

1. Launch the app
2. The app will automatically scan for reMetro devices
3. Tap on your device to connect
4. Enter your WiFi credentials and Metro station code
5. Tap "Configure Device"
6. Wait for confirmation

### BLE Protocol

The app communicates with the ESP32 using the following GATT service:

**Service UUID:** `0000ff10-0000-1000-8000-00805f9b34fb`

**Characteristics:**
- SSID: `0000ff11-0000-1000-8000-00805f9b34fb` (Write)
- Password: `0000ff12-0000-1000-8000-00805f9b34fb` (Write)
- Station Code: `0000ff13-0000-1000-8000-00805f9b34fb` (Write)
- Status: `0000ff14-0000-1000-8000-00805f9b34fb` (Read/Notify)

### Troubleshooting

**No devices found:**
- Make sure Bluetooth is enabled
- Check location permissions (Android)
- Ensure the reMetro device is powered on

**Connection fails:**
- Move closer to the device
- Restart both devices
- Check that no other app is connected to the device

**Provisioning fails:**
- Double-check WiFi credentials
- Ensure the WiFi network is 2.4GHz (ESP32 doesn't support 5GHz)
- Verify the station code is valid (e.g., A01, K01)
