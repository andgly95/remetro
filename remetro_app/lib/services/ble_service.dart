import 'dart:async';
import 'package:flutter/foundation.dart';
import 'package:flutter_blue_plus/flutter_blue_plus.dart';

/// BLE service UUIDs matching ESP32
class BleUuids {
  static final provisioningService = Guid("0000ff10-0000-1000-8000-00805f9b34fb");
  static final ssidCharacteristic = Guid("0000ff11-0000-1000-8000-00805f9b34fb");
  static final passwordCharacteristic = Guid("0000ff12-0000-1000-8000-00805f9b34fb");
  static final stationCharacteristic = Guid("0000ff13-0000-1000-8000-00805f9b34fb");
  static final statusCharacteristic = Guid("0000ff14-0000-1000-8000-00805f9b34fb");
}

enum ProvisioningStatus {
  idle,
  scanning,
  connecting,
  connected,
  provisioning,
  success,
  failed,
}

class BleService extends ChangeNotifier {
  BluetoothDevice? _connectedDevice;
  ProvisioningStatus _status = ProvisioningStatus.idle;
  String _statusMessage = '';
  List<BluetoothDevice> _discoveredDevices = [];
  StreamSubscription? _scanSubscription;

  // Getters
  BluetoothDevice? get connectedDevice => _connectedDevice;
  ProvisioningStatus get status => _status;
  String get statusMessage => _statusMessage;
  List<BluetoothDevice> get discoveredDevices => _discoveredDevices;

  /// Start scanning for reMetro devices
  Future<void> startScan() async {
    _status = ProvisioningStatus.scanning;
    _statusMessage = 'Scanning for reMetro devices...';
    _discoveredDevices.clear();
    notifyListeners();

    try {
      // Check if Bluetooth is available
      if (await FlutterBluePlus.isSupported == false) {
        throw Exception('Bluetooth not supported on this device');
      }

      // Turn on Bluetooth if needed
      if (await FlutterBluePlus.adapterState.first != BluetoothAdapterState.on) {
        _statusMessage = 'Please enable Bluetooth';
        notifyListeners();
        return;
      }

      // Start scanning
      await FlutterBluePlus.startScan(
        timeout: const Duration(seconds: 10),
        androidUsesFineLocation: true,
      );

      // Listen for scan results
      _scanSubscription = FlutterBluePlus.scanResults.listen((results) {
        for (ScanResult result in results) {
          // Filter for reMetro devices
          if (result.device.platformName.startsWith('reMetro-')) {
            if (!_discoveredDevices.contains(result.device)) {
              _discoveredDevices.add(result.device);
              notifyListeners();
            }
          }
        }
      });
    } catch (e) {
      _status = ProvisioningStatus.failed;
      _statusMessage = 'Scan failed: $e';
      notifyListeners();
    }
  }

  /// Stop scanning
  Future<void> stopScan() async {
    await FlutterBluePlus.stopScan();
    await _scanSubscription?.cancel();
    _scanSubscription = null;
    if (_status == ProvisioningStatus.scanning) {
      _status = ProvisioningStatus.idle;
      notifyListeners();
    }
  }

  /// Connect to a reMetro device
  Future<void> connect(BluetoothDevice device) async {
    _status = ProvisioningStatus.connecting;
    _statusMessage = 'Connecting to ${device.platformName}...';
    notifyListeners();

    try {
      await stopScan();
      await device.connect(timeout: const Duration(seconds: 15));
      _connectedDevice = device;
      _status = ProvisioningStatus.connected;
      _statusMessage = 'Connected!';
      notifyListeners();
    } catch (e) {
      _status = ProvisioningStatus.failed;
      _statusMessage = 'Connection failed: $e';
      _connectedDevice = null;
      notifyListeners();
    }
  }

  /// Send WiFi credentials to the device
  Future<void> provision({
    required String ssid,
    required String password,
    required String stationCode,
  }) async {
    if (_connectedDevice == null) {
      throw Exception('Not connected to a device');
    }

    _status = ProvisioningStatus.provisioning;
    _statusMessage = 'Sending credentials...';
    notifyListeners();

    try {
      // Discover services
      List<BluetoothService> services = await _connectedDevice!.discoverServices();

      // Find provisioning service
      BluetoothService? provService;
      for (var service in services) {
        if (service.uuid == BleUuids.provisioningService) {
          provService = service;
          break;
        }
      }

      if (provService == null) {
        throw Exception('Provisioning service not found');
      }

      // Find characteristics
      BluetoothCharacteristic? ssidChar;
      BluetoothCharacteristic? passwordChar;
      BluetoothCharacteristic? stationChar;

      for (var char in provService.characteristics) {
        if (char.uuid == BleUuids.ssidCharacteristic) {
          ssidChar = char;
        } else if (char.uuid == BleUuids.passwordCharacteristic) {
          passwordChar = char;
        } else if (char.uuid == BleUuids.stationCharacteristic) {
          stationChar = char;
        }
      }

      if (ssidChar == null || passwordChar == null || stationChar == null) {
        throw Exception('Required characteristics not found');
      }

      // Send credentials
      debugPrint('Sending SSID...');
      await ssidChar.write(ssid.codeUnits, withoutResponse: false);

      debugPrint('Sending password...');
      await passwordChar.write(password.codeUnits, withoutResponse: false);

      debugPrint('Sending station code...');
      await stationChar.write(stationCode.codeUnits, withoutResponse: false);

      _status = ProvisioningStatus.success;
      _statusMessage = 'Provisioning complete!';
      notifyListeners();

      // Disconnect after a delay
      Future.delayed(const Duration(seconds: 2), () async {
        await disconnect();
      });
    } catch (e) {
      _status = ProvisioningStatus.failed;
      _statusMessage = 'Provisioning failed: $e';
      notifyListeners();
    }
  }

  /// Disconnect from device
  Future<void> disconnect() async {
    if (_connectedDevice != null) {
      await _connectedDevice!.disconnect();
      _connectedDevice = null;
      _status = ProvisioningStatus.idle;
      _statusMessage = '';
      notifyListeners();
    }
  }

  @override
  void dispose() {
    _scanSubscription?.cancel();
    disconnect();
    super.dispose();
  }
}
