# Identify Whether Your STM32F3 Board Uses **LSM303DLHC** or **LSM303AGR**

If you are using an STM32F3 board (commonly **STM32F3DISCOVERY** with `STM32F303VCT6`), you can determine whether it has the older **LSM303DLHC** or newer **LSM303AGR** by checking either:

- Board revision markings (visual inspection)
- Magnetometer register behavior (software check)

* * *

## 1) Visual Inspection (Board Revision)

ST updated STM32F3DISCOVERY revisions around late 2020 due to component lifecycle changes.

- **Older boards** (`MB1035 Rev A/B`) typically use **LSM303DLHC**
- **Newer boards** (`MB1035 Rev C-01`, `D-01`, or later) typically use **LSM303AGR**

> **Where to check:** Flip the board and look for silkscreen text near the ST logo (example: `MB1035 C-01`).

* * *

## 2) Programmatic Identification (I²C Register Check)

Both sensor generations use the same I²C slave addresses:

- **Accelerometer:** `0x19`
- **Magnetometer:** `0x1E`

However, their **magnetometer register maps differ**, which makes identification straightforward.

### Register Comparison

| Component | Register | Address | LSM303DLHC | LSM303AGR |
| --- | --- | ---: | ---: | ---: |
| Accelerometer | `WHO_AM_I_A` | `0x0F` @ (I2C`0x19`) | `0x33` | `0x33` |
| Magnetometer | `WHO_AM_I_M` | `0x4F` @ (I2C`0x1E`) | N/A (typically no valid response) | `0x40` |
| Magnetometer | `IRA_REG_M` | `0x0A` @ (I2C`0x1E`) | `0x48` (`'H'`) | N/A / unused |

To find out the address :

- The suffix "**h**" and the prefix "**0x**" are simply two different ways of writing the exact same mathematical notation. They both mean **Hexadecimal** (Base-16).

- LSM303AGR Data Sheet:  
  ![menu_who_am_I_a.png](docs/screen_shot/menu_who_am_I_a.png)  
  ![who_am_i_m.png](docs/screen_shot/who_am_i_m.png)
- LSM303DLHC Data Sheet:  
  ![ira_reg_m_menu.png](docs/screen_shot/ira_reg_m_menu.png)  
  ![ira_reg_m.png](docs/screen_shot/ira_reg_m.png)

### Detection Flow

1.  Read magnetometer register `0x4F` at I²C address `0x1E`
    - If value is **`0x40`** → sensor is **LSM303AGR**
2.  If step 1 fails or returns invalid data, read register `0x0A` at `0x1E`
    - If value is **`0x48`** → sensor is **LSM303DLHC**

* * *

## 3) Important Initialization Difference (Magnetometer)

If your magnetometer output is stuck at zero, you may be applying init code for the wrong chip.

- **LSM303DLHC**  
  Set continuous-conversion mode by writing `0x00` to `MR_REG_M` (`0x02`)
- **LSM303AGR**  
  Exit power-down mode by writing `0x00` to `CFG_REG_A_M` (`0x60`)

* * *

# Why Two I²C Addresses (`0x19` and `0x1E`)?

Both **LSM303DLHC** and **LSM303AGR** are SiP devices containing two internal sensors:

1.  3-axis accelerometer
2.  3-axis magnetometer

These are exposed as **two separate I²C slave devices** on the same bus.

* * *

## 4) Where These Addresses Come From

### A) Official Datasheets

#### Accelerometer address: `0x19`

- 7-bit binary: `0011001b` → `0x19`
- 8-bit shifted form:
    - Write: `0x32`
    - Read: `0x33`

#### Magnetometer address: `0x1E`

- 7-bit binary: `0001110b` → `0x1E`
- 8-bit shifted form:
    - Write: `0x3C`
    - Read: `0x3D`

> ST kept these addresses unchanged between DLHC and AGR for compatibility.

### B) Runtime Verification (I²C Scanner)

Typical scanner output:

```text
Scanning I2C bus...
Device found at address 0x19 (Accelerometer)
Device found at address 0x1E (Magnetometer)
```

If only one address appears, possible causes include:

- one internal die not initialized,
- sensor held in power-down,
- wiring/bus/configuration issue.

### C) STM32F3DISCOVERY Documentation (UM1570)

In the board schematic section (MEMS sheet), the LSM303 appears as `U5`, with `SCL`/`SDA` connected to the MCU I²C bus. The documentation also references the dual-sensor addressing model used by the component.

* * *

## Quick Practical Checklist

- Check board silkscreen revision (`MB1035 ...`)
- Scan I²C bus for `0x19` and `0x1E`
- Read `0x4F` on `0x1E`:
    - `0x40` → AGR
- Else read `0x0A` on `0x1E`:
    - `0x48` → DLHC
- Apply correct magnetometer init register sequence

* * *

## Notes

- Always confirm whether your HAL/API expects **7-bit** or **8-bit shifted** I²C addresses.
- Many examples online target DLHC and need updates for AGR magnetometer registers.