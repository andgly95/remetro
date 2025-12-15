# reMetro

Reverse engineering and emulating the retro Passenger Information Management System (PIMS) found in the Washington D.C. WMATA Metro stations.

## Project Overview

**reMetro** recreates the iconic LED display signs found in WMATA Metro stations - those distinctive amber/orange displays showing train arrivals, destinations, and car counts. This project provides a complete pipeline from font extraction to physical hardware reproduction.

## Architecture

The project consists of four main components:

### 1. metro-font-builder (Python)
Computer vision tool that extracts the custom pixel font from photographs of actual Metro displays.

**Features:**
- Perspective correction for accurate sampling
- Grid overlay for precise character extraction
- Exports to u8g2 embedded graphics format
- JSON output with pixel coordinates

**Usage:**
```bash
cd metro-font-builder
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt
python src/metro-font-builder.py
```

### 2. metro-render (Rust)
Core rendering library (no_std) that draws Metro-style train prediction displays. This shared library works identically on desktop simulators and embedded hardware.

**Features:**
- Classic 4-row layout: header + 3 train predictions
- Columns: LN (line), CAR (cars), DEST (destination), MIN (minutes)
- Color-coded text (red headers, yellow/green data)
- Uses extracted Metro custom font
- Platform-agnostic (runs on embedded and desktop)

### 3. metro-simulator (Rust)
Desktop preview tool for rapid development and testing.

**Features:**
- SDL2-based window showing the display
- Uses same rendering code as hardware
- Instant feedback for font and layout changes

**Usage:**
```bash
cd metro-simulator
cargo run
```

### 4. metro-esp32 (Rust)
Embedded firmware for ESP32-S3 driving real HUB75 LED matrix panels.

**Tested Hardware:**
- [Adafruit Matrix Portal S3](https://www.adafruit.com/product/5778)
- 3× 64x64 HUB75E RGB LED matrix panels (1/32 scan)
- 5V power supply (sufficient amperage for your panel configuration)

**Display Configuration:**
- 192×64 pixel total resolution (3 panels × 64 wide)
- 2-bit color depth (memory optimized for ESP32-S3)
- Full 64-row addressing using ABCDE address lines

**Features:**
- Embassy async runtime
- DMA-accelerated display updates via LCD_CAM peripheral
- Flicker-free rendering at 20MHz clock

**Current Status:**
- ✅ Static train predictions rendering
- ✅ 64x64 panel support with proper row addressing
- ✅ Multi-panel chaining (tested with 3 panels)
- ⏳ Live WMATA API integration (planned)
- ⏳ WiFi connectivity for live data (planned)
- ⏳ BLE configuration (planned)

## Development Workflow

1. **Extract Font** - Photograph real Metro sign → Run metro-font-builder → Generate .u8g2font file
2. **Develop Rendering** - Write code in metro-render → Test in metro-simulator
3. **Deploy to Hardware** - Flash metro-esp32 → Display on physical LED matrix

## Technical Details

**Language:** Rust (embedded components) + Python (font extraction)

**Key Technologies:**
- Embassy async runtime for ESP32
- HUB75 LED matrix protocol
- u8g2 embedded graphics library
- embedded-graphics ecosystem

**Build System:** Cargo workspace with shared dependencies

**Code Reuse:** The `metro-render` library is shared between simulator and hardware via path dependencies, ensuring identical behavior across platforms.

## Building

### Prerequisites
- Rust toolchain (latest stable)
- Python 3.8+ (for font builder)
- SDL2 development libraries (for simulator)
- ESP32 toolchain (for hardware, see metro-esp32 for details)

### Build Simulator
```bash
cargo build --package metro-simulator
cargo run --package metro-simulator
```

### Build & Flash ESP32 Firmware

**Prerequisites:**
```bash
# Install ESP Rust toolchain
cargo install espup
espup install

# Source the ESP environment (required each terminal session)
source ~/export-esp.sh

# Install flash tool
cargo install espflash
```

**Build and Flash:**
```bash
cd metro-esp32

# Build
cargo build --release

# Flash to connected Matrix Portal S3
espflash flash --chip esp32s3 target/xtensa-esp32s3-none-elf/release/metro-esp32

# Flash and monitor serial output
espflash flash --monitor --chip esp32s3 target/xtensa-esp32s3-none-elf/release/metro-esp32
```

**Panel Configuration:**
The firmware is configured for 3× 64x64 panels chained together. If using different panels, adjust these constants in `src/main.rs`:
```rust
const ROWS: usize = 64;   // Panel height (64 for 64x64 panels)
const COLS: usize = 192;  // Total width (panels × 64)
const BITS: u8 = 2;       // Color depth (2-4, lower = less memory)
```

## Current Status

**Working:**
- ✅ Font extraction from photos
- ✅ Custom Metro font rendering
- ✅ Desktop simulator with accurate display
- ✅ ESP32-S3 firmware on Adafruit Matrix Portal S3
- ✅ HUB75E 64x64 panel support (1/32 scan, ABCDE addressing)
- ✅ Multi-panel chaining (3× 64x64 = 192×64 display)
- ✅ Static train prediction display

**In Progress:**
- ⏳ WMATA real-time API integration
- ⏳ WiFi connectivity for live data
- ⏳ Dynamic train arrival updates
- ⏳ BLE configuration interface

## Hardware Notes

**Panel Compatibility:**
The esp-hub75 driver works with standard HUB75/HUB75E panels. For 64x64 panels:
- Must use 1/32 scan panels with E address line
- `invert-blank` feature may be required (enabled by default in this project)
- 2-bit color depth recommended for 3+ panel configurations due to memory constraints

**Wiring:**
The Matrix Portal S3 has a built-in HUB75 connector. Simply plug the first panel's input into the Matrix Portal, then chain panels via their output→input connectors.

## License

See [LICENSE](LICENSE) file for details.

## Acknowledgments

This project is a fan recreation and is not affiliated with WMATA or any Metro transit authority.
