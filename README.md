# Get To Know I2C

A hands-on embedded Rust project for learning **I2C (Inter-Integrated Circuit)** protocol communication on ARM Cortex-M microcontrollers.

## 📚 Project Overview

This project demonstrates how to communicate with an **LSM303 magnetometer sensor** using the I2C protocol. It covers the fundamentals of I2C communication, including:

- **I2C Protocol Basics**: START/STOP conditions, address phases, read/write operations
- **Register Addressing**: Reading sensor registers to identify and interact with the device
- **Hardware Control**: Direct manipulation of I2C peripheral registers (CR2, ISR, TXDR, RXDR)
- **Debugging**: Using ITM (Instrumentation Trace Macrocell) for real-time output monitoring

## 🎯 Learning Objectives

1. **I2C Communication Protocol**
   - Master-Slave architecture
   - Address acknowledgment (ADDR flag)
   - Transmit and receive modes
   - START/STOP/RESTART conditions

2. **Microcontroller Peripherals**
   - I2C peripheral configuration and control
   - Register-level programming
   - Interrupt flag management (TXIS, RXNE, TC flags)
   - Timeout handling

3. **Sensor Integration**
   - Reading sensor identification registers (WHO_AM_I)
   - Understanding magnetometer register mapping
   - Handling LSM303 (DLHC/AGR) variants

4. **Embedded Rust Debugging**
   - ITM stimulus port output
   - GDB debugging with OpenOCD
   - Real-time program monitoring

## 🔌 Hardware Requirements

- **Microcontroller**: STM32 with I2C1 peripheral (ARM Cortex-M)
- **Sensor**: LSM303DLHC or LSM303AGR 3-axis magnetometer
- **Debugging Interface**: 
  - ST-LINK or compatible debugger
  - OpenOCD support
  - SWD (Serial Wire Debug) connection
- **Connections**:
  - I2C1 SDA and SCL lines to magnetometer
  - Pull-up resistors on I2C bus (typically 4.7kΩ)

## 📁 Project Structure

```
get_to_know_i2c/
├── src/
│   └── main.rs           # Main I2C communication code
├── auxiliary/            # Helper crate with initialization and utilities
│   ├── src/
│   │   └── lib.rs
│   └── Cargo.toml
├── Cargo.toml            # Project manifest
├── openocd.gdb           # GDB debugging script
└── README.md             # This file
```

## 🛠️ How to Build

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add embedded Rust target
rustup target add thumbv7em-none-eabihf

# Install OpenOCD (for debugging)
# On Ubuntu/Debian:
sudo apt-get install openocd

# On macOS:
brew install open-ocd
```

### Build the Project

```bash
cd get_to_know_i2c
cargo build --release
```

The compiled binary will be in `target/thumbv7em-none-eabihf/release/get_to_know_i2c`

## 🐛 How to Debug

### Terminal 1: Start OpenOCD

```bash
openocd -f interface/stlink.cfg -f target/stm32l4x.cfg
```

### Terminal 2: Connect GDB Debugger

```bash
gdb target/thumbv7em-none-eabihf/release/get_to_know_i2c
```

Then run the GDB script:

```gdb
source openocd.gdb
```

This will:
- Connect to the microcontroller via OpenOCD
- Configure ITM output to `itm.log`
- Flash the program to the device
- Set breakpoints at `main`, `DefaultHandler`, and `HardFault`
- Continue execution until the first breakpoint

### View Real-Time Output

```bash
# In another terminal, monitor ITM output:
tail -f itm.log
```

## 📋 Code Walkthrough

### Main Stages

**STAGE 0: Reset & Clear I2C Peripheral**
- Disable and re-enable the I2C peripheral
- Clear all interrupt flags to ensure a clean state

**STAGE 1: Standard I2C Addressing Sequence**
- Generate START condition
- Send magnetometer slave address (0x3C) with write bit
- Wait for ADDR flag (slave acknowledgment)
- Send register address (WHO_AM_I_M = 0x4F)
- Wait for transmission complete (TC flag)

**STAGE 2: Read Register Contents**
- Generate RESTART condition
- Set read mode (RD_WRN = 1)
- Wait for RXNE flag (receive buffer ready)
- Read the data byte from RXDR
- AUTOEND trigger sends STOP automatically

### Key I2C Registers Used

| Register | Purpose |
|----------|---------|
| CR2 | Control register: START, RESTART, STOP, address, read/write mode |
| ISR | Status flags: BUSY, ADDR, TXIS, RXNE, TC |
| TXDR | Transmit data register (write slave address or data) |
| RXDR | Receive data register (read incoming data) |
| ICR | Interrupt clear register (clear status flags) |

## 🎓 Expected Output

When the program runs successfully, you should see:

```
Starting I2C reset...
I2C disabled
I2C re-enabled
ISR after reset: 0x[value]
ISR before START: 0x[value]
Waiting for tc address...
TX buffer ready...
0x4F - 0b01000000
```

Where `0x4F` is the WHO_AM_I register value for the LSM303AGR magnetometer.

## 🔧 Sensor Configuration

### LSM303 Variants

The code supports two magnetometer variants:

```rust
const MAGNETOMETER: u16 = 0b0011_1100;      // LSM303DLHC (old)
// const MAGNETOMETER: u16 = 0b0001_1110;   // LSM303AGR (new)
```

Uncomment the appropriate address based on your sensor version.

### Common Registers

| Register | Address | Purpose |
|----------|---------|---------|
| WHO_AM_I | 0x4F | Magnetometer identification |
| OUT_X_H | 0x03 | X-axis magnetic field (high byte) |
| IRA_REG | 0x0A | Configuration register |

### Register Comparison

| Component | Register | Address | LSM303DLHC | LSM303AGR |
|---|---|---:|---:|---:|
| Accelerometer | `WHO_AM_I_A` | `0x0F` @ (I2C`0x19`) | `0x33` | `0x33` |
| Magnetometer | `WHO_AM_I_M` | `0x4F` @ (I2C`0x1E`) | N/A (typically no valid response) | `0x40` |
| Magnetometer | `IRA_REG_M` | `0x0A` @ (I2C`0x1E`) | `0x48` (`'H'`) | N/A / unused |

## 💡 Tips & Troubleshooting

### I2C Communication Issues

- **ADDR timeout**: Slave device not responding
  - Check I2C bus connections
  - Verify slave address matches your sensor
  - Ensure pull-up resistors are present

- **TXIS never sets**: TX buffer not ready
  - Check if I2C peripheral is properly initialized
  - Verify NBYTES field is set correctly

- **RXNE timeout**: No data received
  - Confirm register address was sent correctly
  - Check sensor power supply
  - Verify sensor responds to WHO_AM_I read

### Debugging

- Use `iprintln!` macros to log debug information to ITM
- Monitor `itm.log` in real-time while code runs
- Set breakpoints at critical sections (START condition, ADDR received, etc.)

## 📚 References

- [STM32 I2C Protocol Reference](https://www.st.com/resource/en/reference_manual/dm00043574.pdf#page=830&zoom=100,89,116)
- [LSM303 Datasheet](https://www.st.com/resource/en/datasheet/lsm303agr.pdf#page=38&zoom=100,81,117)


