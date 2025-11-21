// BLE Service configuration for WiFi provisioning
//
// TODO: This module needs to be implemented with the correct trouble-host 0.5.0 API
// The structure below shows what needs to be created, but the API calls need to be updated
// See: https://github.com/embassy-rs/trouble for examples

use trouble_host::prelude::*;

/// BLE Service UUIDs
/// Primary provisioning service UUID
pub const PROVISIONING_SERVICE_UUID: Uuid = Uuid::new_long([
    0x00, 0x00, 0xFF, 0x10, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

/// Characteristic UUIDs
/// WiFi SSID characteristic (write)
pub const SSID_CHAR_UUID: Uuid = Uuid::new_long([
    0x00, 0x00, 0xFF, 0x11, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

/// WiFi Password characteristic (write)
pub const PASSWORD_CHAR_UUID: Uuid = Uuid::new_long([
    0x00, 0x00, 0xFF, 0x12, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

/// Station code characteristic (write)
pub const STATION_CHAR_UUID: Uuid = Uuid::new_long([
    0x00, 0x00, 0xFF, 0x13, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

/// Status characteristic (read, notify)
pub const STATUS_CHAR_UUID: Uuid = Uuid::new_long([
    0x00, 0x00, 0xFF, 0x14, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

// TODO: Implement GATT service building with trouble-host 0.5.0 API
// The trouble-host API changed significantly. Need to:
// 1. Review trouble-host examples for current GATT service creation
// 2. Create AttributeTable with correct generic parameters
// 3. Add characteristics with proper builders
// 4. Return handles for use in event handling
