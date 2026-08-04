
* * *

# 🔌 I2C Communication Cheat Sheet: STM32F3 & LSM303AGR

## 🤝 1. Master vs. Slave

- 👑 **Master:** Microcontroller (`STM32F3`) — *Controls clock & initiates transfers*
- 🏷️ **Slave:** Sensor (`LSM303AGR` Magnetometer) — *Responds to Master*

* * *

## 📌 2. SCL/SDA Pins vs. SADD (Device Address)

> 💡 **Key Distinction:** Wires are shared physical paths, while addresses are logical register identifiers.

- 🛤️ **SCL (Serial Clock) & SDA (Serial Data):** Physical wires/pins shared by **all** devices on the same I2C bus.
- 🔢 **`SADD[9:0]`:** Slave Device Address stored in the control register (*not a physical pin address*).
- **7-bit mode:** Uses `SADD[7:1]`; bit `SADD[0]` is ignored.
- **10-bit mode:** Uses full `SADD[9:0]`.

* * *

## 🎛️ 3. How Many Slaves Can Be Controlled?

Each slave device **must** have a unique address on the bus. The master initiates communication with a target device by broadcasting its specific address.

| Addressing Mode | Total Combinations | Reserved Addresses | Usable Slaves |
| --- | --- | --- | --- |
| **7-bit Mode** | $2^7 = 128$ | ~16 | **~112 devices** |
| **10-bit Mode** | $2^{10} = 1024$ | Reserved ranges vary | **~1000+ devices** |

* * *

## 🔄 4. Why `rd_wrn().clear_bit()` First, Then `.set_bit()`?

This follows standard **I2C Register Read Protocol**. Because a slave contains multiple internal registers, you cannot read data directly without specifying *where* to read from.

```
       [STAGE 1: WRITE]                      [STAGE 2: READ]
Master ───────────────> Slave          Master <─────────────── Slave
 "I want register 0x0A"                 "Here is data from 0x0A"

```

### Step-by-Step Execution

#### Stage 1: Target Selection (Write Mode)

Tell the slave *which* internal register address you intend to read.

```rust
w.rd_wrn().clear_bit(); // Write mode (0)
// Broadcast register address: IRA_REG_M (0x0A)

```

#### Stage 2: Data Retrieval (Read Mode)

Switch bus direction to receive the payload from the selected register.

```rust
w.rd_wrn().set_bit();   // Read mode (1)
// Receive data byte from slave

```
![i2c_cr2_data_sheet.png](docs/screen_shot/i2c_cr2_data_sheet.png)

![rd_wrn_info.png](docs/screen_shot/rd_wrn_info.png)
* * *

---

# 🛰️ How the I2C Address Broadcast Works (STM32F3)

When working with the STM32F3 I2C peripheral, hardware handles the bit-banging low-level signaling for you as soon as control registers are set.

---

## ⚙️ 1. Peripheral Configuration & Triggering

Writing to the `CR2` (Control Register 2) automatically triggers the hardware sequence:

```rust
// Configure & Start
i2c1.cr2.write(|w| {
    w.start().set_bit();          // 1. Trigger START condition
    w.sadd().bits(MAGNETOMETER);  // 2. Load 7-bit slave address (0b0011110 = 0x1E)
    w.rd_wrn().clear_bit()        // 3. Set R/W direction to Write (0)
});

```

> ⚡ **What Hardware Transmits Automatically:**
> 1. **START Condition** (SDA pulled LOW while SCL is HIGH)
> 2. **7-bit Address** (`0x1E`)
> 3. **R/W Bit** (`0` for Write)
>
>
> 📦 **Total:** 8 bits + ACK bit sent by hardware on the bus.

---

## ⏳ 2. Waiting for Hardware Acknowledgment

Before writing data, the core must poll the **TXIS** (*Transmit Interrupt Status*) flag in the `ISR` register to confirm the slave accepted the address packet:

```rust
// Wait for hardware buffer ready
while i2c1.isr.read().txis().bit_is_clear() {}

```

### What `TXIS == 1` confirms:

* 🟢 **Broadcast Complete:** Address + R/W bit finished transmitting.
* 🤝 **Slave Acknowledged:** The target slave responded with an **ACK**.
* 📤 **TX Buffer Ready:** Hardware is ready to accept the next byte into `TXDR`.

![i2c_isr_menu.png](docs/screen_shot/i2c_isr_menu.png)
![i2c_isr_txis_define.png](docs/screen_shot/i2c_isr_txis_define.png)
---
## ⏳ 3. Waiting for Slave (ACK) Acknowledgment (LSM303AGR)

Waiting for the slave to acknowledge the address is crucial. The master must ensure the slave is ready to receive data before proceeding.

```rust
// Wait for slave acknowledgment
while i2c1.isr.read().addr().bit_is_clear() {}
```
### What `ADDR == 1` confirms:

* 🟢 **Address Acknowledged:** The slave has acknowledged the address.
* 📤 **Ready for Data:** The slave is ready to receive or send data.

![i2c_isr_menu.png](docs/screen_shot/i2c_isr_menu.png)

![i2c_isr_addr_define.png](docs/screen_shot/i2c_isr_addr_define.png)
---
## 4. Send the Register Address (0x4F/(WHO_AM_I_M)) to the Slave (LSM303AGR)
```rust
// Send register address to slave
i2c1.txdr.write(|w| w.txdata().bits(0x4F)); // WHO_AM_I_M register address
``` 
### What `TXDR` (Transmit Data Register) does:

* 🟢 **Transmit Data Register:** Data Buffering - Holds the byte to be transmitted across the I2C bus.
* 📤 **Next Step:** Hardware automatically shifts out the byte on the bus.
  * Hardware Shift Engine: Writing to TXDR automatically triggers the hardware state machine to shift out the 8 bits (MSB first) onto SDA.
* 📦 **Total:** 8 bits + ACK bit sent by hardware on the bus.
  * ACK Handling: The hardware automatically clocks a 9th bit cycle to receive the ACK/NACK response from the slave device.

> ⚡ **Key Takeaway:** You don't manually shift out bits. Writing to `TXDR` hands control off to the STM32 I2C hardware engine!
> 
> Important: Always verify that TXIS == 1 before writing to TXDR to ensure the transmit buffer is clear and ready for the next payload.

![i2c_txdr.png](docs/screen_shot/i2c_txdr.png)

You can tell it require TXE (Transmit Data Register Empty) to be set before writing to TXDR, but in this case,
TXIS is the more relevant flag for confirming that the hardware is ready to accept the next byte.

---
## TXE vs TXIS

Both flags indicate the **Transmit Data Register is empty and ready**, but they represent **different conditions**:

| Flag | Meaning | When Set |
|------|---------|----------|
| **TXE** | Transmit Data Register Empty | Register is empty and ready to accept data |
| **TXIS** | Transmit Interrupt Status | Register is empty AND the slave has **acknowledged the address** |

## Key Difference

**TXIS is a superset of TXE.** When TXIS is set, it means:
1. ✅ The transmit buffer is empty (like TXE)
2. ✅ **AND** the slave has already acknowledged the address broadcast

In your code, you're waiting for **TXIS** (not TXE):

```rust
while i2c1.isr.read().txis().bit_is_clear() {
    txis_timeout += 1;
    // ...
}
```

This is the **correct approach** for I2C register reads because:

- **TXIS confirms:** The slave acknowledged your address broadcast, and the hardware is ready for the next byte
- **TXE alone would not guarantee:** The slave has acknowledged yet—you might write data before the slave is ready

## Timeline 

```
1. CR2.START set → Hardware broadcasts address
2. Poll TXIS → Wait for slave ACK (hardware sets TXIS when ACK received)
3. TXDR write → Send register address byte
4. Poll TC → Wait for transmission complete
```
- So -> TXIS being set means both TXE is set **AND** the address has been acknowledged. TXE alone doesn't guarantee the slave is ready—TXIS does.
---
## 5. Wait for Transmission Complete (TC) Before Next Action
```rust
// Wait for transmission complete
while i2c1.isr.read().tc().bit_is_clear() {}
```
### What `TC == 1` confirms:
* 🟢 **Transmission Complete:** The last byte (register address) has been fully transmitted.
* 📤 **Ready for Next Step:** The master can now either send more data or initiate a repeated start for reading.
* 📦 **Total:** 8 bits + ACK bit sent by hardware on the bus.

![i2c_isr_menu.png](docs/screen_shot/i2c_isr_menu.png)

![i2c_isr_tc_define.png](docs/screen_shot/i2c_isr_tc_define.png)

### Another explaination: 
  - TC Flag Behavior
    - TC (Transmission Complete) is set when:
        - ✅ All NBYTES have been transmitted
        - ✅ The slave has acknowledged each byte
        - ✅ No more data is being shifted out
    - TC is independent of AUTOEND. It gets set regardless of the AUTOEND setting.
  - AUTOEND vs Manual STOP Control

    | Condition | What Happens |
    |-----------|--------------|
    | AUTOEND = 0 | Hardware does NOT automatically send STOP after TC. You must manually set CR2.STOP = 1 |
    | AUTOEND = 1 | Hardware automatically sends STOP when TC is set (no manual action needed) |

Stage 1 (Write):
1. START + address broadcast
2. TXDR write (register address)
3. TC is set → Transmission complete
4. TC still set, but NO STOP sent (AUTOEND=0)
5. CR2.START set again → Repeated START (not STOP!)

Stage 2 (Read):
1. Repeated START + address broadcast (read mode)
2. RXDR read (receive data)
3. TC is set → Transmission complete
4. AUTOEND=1 → Hardware automatically sends STOP

### Key Point
  - TC being set ≠ STOP being sent. TC just means "all bytes are done." Whether STOP is sent depends on AUTOEND:
      - AUTOEND=0: TC is set, but you need to manually trigger STOP
      - AUTOEND=1: TC is set, and hardware automatically triggers STOP

---
## 6. Receive the Data from Slave (LSM303AGR)

```rust
// Wait for receive buffer to have data (RXNE = Receive Not Empty)
while i2c1.isr.read().rxne().bit_is_clear() {}

// Read data from slave
let received_data = i2c1.rxdr.read().rxdata().bits();
``` 
### What RXNE == 1 confirms:
* 🟢 **Data Available:** The receive buffer has a full byte of data ready to read.
* 📥 **Ready to Read:** Hardware has finished receiving the byte from the slave.

![i2c_isr_menu.png](docs/screen_shot/i2c_isr_menu.png)
![ic2_isr_rxne_define.png](docs/screen_shot/ic2_isr_rxne_define.png)

### What `RXDR` (Receive Data Register) does:
* 🟢 **Receive Data Register:** Holds the byte received from the slave device.
* 📤 **Next Step:** Hardware automatically shifts in the byte from the bus into RXDR
* 📦 **Total:** 8 bits + ACK bit sent by hardware on the bus.

![i2c_rxdr.png](docs/screen_shot/i2c_rxdr.png)
---
## 📌 Summary

| Step | Code Responsible | Action Taken |
| --- | --- | --- |
| **1. Broadcast** | `sadd` + `rd_wrn` + `start()` | **Hardware** automatically generates START, sends address, and sets mode. |
| **2. Wait** | `while txis().bit_is_clear()` | **Software** blocks until hardware confirms slave **ACK** and ready status. |
| **3. Wait for ACK** | `while addr().bit_is_clear()` | **Software** blocks until slave acknowledges the address. |
| **4. Send Register Address** | `txdr.write()` | **Hardware** automatically shifts out the register address byte and handles ACK/NACK. |
| **5. Wait for Transmission Complete** | `while tc().bit_is_clear()` | **Software** blocks until the last byte has been fully transmitted. |
| **6. Receive Data** | `while rxne().bit_is_clear()` + `rxdr.read()` | **Hardware** automatically shifts in the received byte from the slave into RXDR. |
> 💡 **Key Takeaway:** You don't manually shift out bits. Writing to `CR2` hands control off to the STM32 I2C hardware engine!

---