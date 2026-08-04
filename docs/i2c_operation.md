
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

* * *

---

# 🛰️ How the I2C Address Broadcast Works (STM32F3)

When working with the STM32F3 I2C peripheral, hardware handles the bit-banging low-level signaling for you as soon as control registers are set.

---

## ⚙️ 1. Peripheral Configuration & Triggering

Writing to the `CR2` (Control Register 2) automatically triggers the hardware sequence:

```rust
// Lines 24-28: Configure & Start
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
// Line 30: Wait for hardware buffer ready
while i2c1.isr.read().txis().bit_is_clear() {}

```

### What `TXIS == 1` confirms:

* 🟢 **Broadcast Complete:** Address + R/W bit finished transmitting.
* 🤝 **Slave Acknowledged:** The target slave responded with an **ACK**.
* 📤 **TX Buffer Ready:** Hardware is ready to accept the next byte into `TXDR`.

---

## 📌 Summary

| Step | Code Responsible | Action Taken |
| --- | --- | --- |
| **1. Broadcast** | `sadd` + `rd_wrn` + `start()` | **Hardware** automatically generates START, sends address, and sets mode. |
| **2. Wait** | `while txis().bit_is_clear()` | **Software** blocks until hardware confirms slave **ACK** and ready status. |

> 💡 **Key Takeaway:** You don't manually shift out bits. Writing to `CR2` hands control off to the STM32 I2C hardware engine!

---