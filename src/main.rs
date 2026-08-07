#![deny(unsafe_code)]
#![no_main]
#![no_std]

#[allow(unused_imports)]
use auxiliary::{entry, iprint, iprintln, prelude::*};

// Slave address
const MAGNETOMETER: u16 = 0b0011_1100; //old LSM303DLHC
//const MAGNETOMETER: u16 = 0b0001_1110;      // new LSM303AGR


// Addresses of the magnetometer's registers
const OUT_X_H_M: u8 = 0x03;
const IRA_REG_M: u8 = 0x0A; //LSM303DLHC

// Addresses of the magnetometer's registers. LSM303AGR
const WHO_AM_I_M: u8 = 0x4F;

const OUTX_L_REG_M: u8 = 0x68;
const OUTX_H_REG_M: u8 = 0x69;
const OUTY_L_REG_M: u8 = 0x6A;
const OUTY_H_REG_M: u8 = 0x6B;
const OUTZ_L_REG_M: u8 = 0x6C;
const OUTZ_H_REG_M: u8 = 0x6D;

/*
CR2: SADD1, RD_WRN, NBYTES, START, AUTOEND
ISR: TXIS, RXNE, TC
TXDR: TXDATA
RXDR: RXDATA
*/
#[entry]
fn main() -> ! {
    let (i2c1, mut _delay, mut itm) = auxiliary::init();
    // ==========================================
    // STAGE 0: Reset & Clear I2C Peripheral State
    // ==========================================
    {
        iprintln!(&mut itm.stim[0], "Starting I2C reset...");

        // Reset I2C peripheral
        i2c1.cr1.modify(|_, w| w.pe().clear_bit()); // Disable I2C
        iprintln!(&mut itm.stim[0], "I2C disabled");

        // Wait longer
        for _ in 0..100000 {
            cortex_m::asm::nop();
        }

        // Check if BUSY cleared
        if i2c1.isr.read().busy().bit_is_set() {
            iprintln!(
                    &mut itm.stim[0],
                    "WARNING: BUSY bit still set after disable!"
                );
        }

        // Re-enable
        i2c1.cr1.modify(|_, w| w.pe().set_bit());
        iprintln!(&mut itm.stim[0], "I2C re-enabled");

        // Clear all interrupt flags
        i2c1.icr.write(|w| {
            w.stopcf().set_bit();
            w.nackcf().set_bit();
            w.alertcf().set_bit();
            w.berrcf().set_bit();
            w.arlocf().set_bit()
        });

        iprintln!(
                &mut itm.stim[0],
                "ISR after reset: 0x{:08X}",
                i2c1.isr.read().bits()
            );
    }
    loop {

        // ==========================================
        // STAGE 1: Standard I2C Addressing Sequence
        // ==========================================

        // Stage 1: Send the address of the register we want to read to the
        // Target selection (Write Mode)
        // magnetometer
        {
            iprintln!(
                &mut itm.stim[0],
                "ISR before START: 0x{:08X}",
                i2c1.isr.read().bits()
            );
            // Broadcast START
            // Broadcast the MAGNETOMETER address with the R/W bit set to Write
            i2c1.cr2.write(|w| {
                w.start().set_bit(); // Trigger START
                w.sadd().bits(MAGNETOMETER); // Slave address (0b0011_1100) Magnetometer
                w.rd_wrn().clear_bit(); // Write mode bit 0 is master request a write transfer
                w.nbytes().bits(1); // Number of bytes to send (1 byte for the register address)
                // THe NBYTES field tell the i2c peripheral how many bytes to expect/transmit.
                // Without it, the hardware may not properly manage the address and data phases.
                w.autoend().clear_bit() // Autoend send STOP automatically after NBYTES have been transferred.
                // We will manually send STOP after reading the data.
                //      AUTOEND bit (in CR2):
                //          When AUTOEND = 1 → Hardware automatically sends STOP after all NBYTES have been transferred
                //          When AUTOEND = 0 → Hardware does NOT send STOP automatically; you must manually send it
            });

            // Wait for ADDR bit (address acknowledged by slave)
            // When ADDR bit is clear   -> The slave address has not yet been ack. the loop is continue
            //
            // When the ADDR bit is set -> The slave address has been ACK by the LSM303AGR (slave device)
            //                          -> The loop exits and proceeds to the next stage.

            // DEBUG: Print the address being sent
            iprintln!(&mut itm.stim[0], "Sending START with address: 0b{:08b} (0x{:02X})",
                MAGNETOMETER, MAGNETOMETER);


            // Wait for ADDR with timeout counter
            let mut addr_timeout = 0;

            while i2c1.isr.read().addr().bit_is_clear() {
                addr_timeout += 1;
                if addr_timeout > 10000 {
                    iprintln!(&mut itm.stim[0], "ADDR timeout - slave not responding ?");
                    iprintln!(&mut itm.stim[0], "ISR: 0x{:08X}", i2c1.isr.read().bits());
                    iprintln!(&mut itm.stim[0], "ISR details - BUSY: {}, TxDir: {}",
                        i2c1.isr.read().busy().bit_is_set(),
                        i2c1.isr.read().txis().bit_is_set()
                    );
                    break;
                }
                //iprintln!(&mut itm.stim[0], "Waiting for ADDR...");
            }
            // After the ADDR wait loop, add this:
            if i2c1.isr.read().addr().bit_is_set() {
                // Clear ADDR flag by reading ISR (required!)
                i2c1.icr.write(|w| w.addrcf().set_bit());
                iprintln!(&mut itm.stim[0], "ADDR cleared");
            }

            // Check if we actually got ADDR, if not skip to next loop
            /*            if i2c1.isr.read().addr().bit_is_clear() {
                            iprintln!(&mut itm.stim[0], "Skipping transaction, waiting for next iteration");
                            continue;  // Skip STAGE 2, go back to reset
                        }*/

            // Check if we actually got ADDR, if not skip to next loop
            /*            if i2c1.isr.read().addr().bit_is_clear() {
                            iprintln!(&mut itm.stim[0], "ADDR timeout - sending STOP to release bus");

                            // Send STOP to release the bus
                            i2c1.cr2.modify(|_, w| w.stop().set_bit());

                            // Wait for STOP to complete
                            let mut stop_wait = 0;
                            while i2c1.isr.read().stopf().bit_is_clear() && stop_wait < 50000 {
                                stop_wait += 1;
                            }

                            // Clear STOP flag
                            if i2c1.isr.read().stopf().bit_is_set() {
                                i2c1.icr.write(|w| w.stopcf().set_bit());
                                iprintln!(&mut itm.stim[0], "Bus released via STOP");
                            }

                            continue;  // Now skip to next iteration
                        }*/

            // Wait until we can send more data
            // IMPORTANT: The TXIS flag is set when the transmit data register (TXDR)
            // is empty and the data byte can be written to it.
            //          => Wait for TXIS (TX buffer is empty and ready for data)
            let mut txis_timeout = 0;
            while i2c1.isr.read().txis().bit_is_clear() {
                txis_timeout += 1;
                if txis_timeout % 10000 == 0 {
                    iprintln!(
                        &mut itm.stim[0],
                        "Waiting for TXIS buffer ready ... ISR: 0x{:08X}",
                        i2c1.isr.read().bits()
                    );
                }
                //iprintln!(&mut itm.stim[0], "TXIS buffer ready...");
            }

            // Send the address of the register that we want to read:
            //      IRA_REG_M       ->LSM303DLHC
            //      WHO_AM_I_M      -> LSM303AGR
            //      OUTX_L_REG_M    -> LSM303AGR
            i2c1.txdr.write(|w| w.txdata().bits(OUTX_L_REG_M));

            // Wait for Transmission Complete (TC) flag
            while i2c1.isr.read().tc().bit_is_clear() {
                iprintln!(&mut itm.stim[0], "Waiting for tc address...");
            }
            iprintln!(&mut itm.stim[0], "TX buffer ready...");
        }
        // ==========================================
        // STAGE 2: Read Register Contents
        // ==========================================

        // Stage 2: Receive the contents of the register we asked for
        {
            // Broadcast RESTART
            i2c1.cr2.modify(|_, w| {
                w.start().set_bit();                 // Trigger START
                w.nbytes().bits(6);            // Number of Byte send is 6
                w.rd_wrn().set_bit();               // Read mode
                w.autoend().set_bit()
                // We will manually send STOP after reading the data.
                //      AUTOEND bit (in CR2):
                //          When AUTOEND = 1 → Hardware automatically sends STOP after all NBYTES have been transferred
                //          When AUTOEND = 0 → Hardware does NOT send STOP automatically; you must manually send it
            });
            let mut buffer = [0u8; 6];
            for byte in &mut buffer {
                // wait until we can receive more data
                // Wait for the receive is ready
                while i2c1.isr.read().rxne().bit_is_clear() {
                    iprintln!(&mut itm.stim[0], "Waiting for RXNE buffer ready...");
                }
                // Receive the contents of the register
                *byte = i2c1.rxdr.read().rxdata().bits();
            }
            iprintln!(&mut itm.stim[0], "buffer: {:?}", &buffer);
            //iprintln!(&mut itm.stim[0], "0x{:02X} - 0b{:08b}", WHO_AM_I_M, buffer[0]);

            let x_l = u16::from(buffer[0]);
            let x_h = u16::from(buffer[1]);
            let z_l = u16::from(buffer[2]);
            let z_h = u16::from(buffer[3]);
            let y_l = u16::from(buffer[4]);
            let y_h = u16::from(buffer[5]);

            let x = ((x_h << 8) + x_l) as i16;
            let y = ((y_h << 8) + y_l) as i16;
            let z = ((z_h << 8) + z_l) as i16;

            iprintln!(&mut itm.stim[0], "Check {:?}", (x, y, z));
            _delay.delay_ms(1_000_u16);


            // Broadcast STOP
            /*            i2c1.cr2.modify(|_, w| {
                           w.stop().set_bit()
                        });*/
            // the auto stop is set so we do not need to manually set it to stop

        }

        // Expected output: 0x0A - 0b01001000 -> IRA_REG_M
        // Expected output: 0x4F - 0b01000000 -> WHO_AM_I_M
        //iprintln!(&mut itm.stim[0], "0x{:02X} - 0b{:08b}", WHO_AM_I_M, byte);

        //loop{}
    }
}
