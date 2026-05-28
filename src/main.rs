// cargo clippy -- -W clippy::all  -W clippy::pedantic

use core::time::Duration;
use std::env;

/*
Lenovo Legion 5i Pro 2022:

Vendor = 048D
Product = C975

HEADER ........... cc
HEADER ........... 16
EFFECT ........... 01 - static / 03 - breath / 04 - wave / 06 - hue
SPEED ............ 01 / 02 / 03 / 04
BRIGHTNESS ....... 01 / 02
RED SECTION 1 .... 00-ff
GREEN SECTION 1 .. 00-ff
BLUE SECTION 1 ... 00-ff
RED SECTION 2 .... 00-ff
GREEN SECTION 2 .. 00-ff
BLUE SECTION 2 ... 00-ff
RED SECTION 3 .... 00-ff
GREEN SECTION 3 .. 00-ff
BLUE SECTION 3 ... 00-ff
RED SECTION 4 .... 00-ff
GREEN SECTION 4 .. 00-ff
BLUE SECTION 4 ... 00-ff
UNUSED ........... 00
WAVE MODE RTL .... 00 / 01
WAVE MODE LTR .... 00 / 01
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00
UNUSED ........... 00

Payload description source: https://github.com/imShara/l5p-kbl
*/

fn main() {
    const VENDOR_ID: u16 = 0x048D;
    const PRODUCT_ID: u16 = 0xC975;

    let args: Vec<String> = env::args().collect();
    let mut effect: u8 = 0x01;
    let mut r: u8 = 0x00;
    let mut g: u8 = 0x00;
    let mut b: u8 = 0x00;
    if args.len() > 1 {
        match args[1].as_str() {
            "white" => {
                r = 0xff;
                g = 0xff;
                b = 0xff;
            }
            "black" => {
                r = 0x05;
                g = 0x05;
                b = 0x05;
            }
            "red" => {
                r = 0xff;
                g = 0x00;
                b = 0x00;
            }
            "green" => {
                r = 0x00;
                g = 0xff;
                b = 0x00;
            }
            "blue" => {
                r = 0x00;
                g = 0x00;
                b = 0xff;
            }
            "yellow" => {
                r = 0xff;
                g = 0xff;
                b = 0x00;
            }
            "pink" => {
                r = 0xff;
                g = 0x00;
                b = 0xff;
            }
            "cyan" => {
                r = 0x00;
                g = 0xff;
                b = 0xff;
            }
            "orange" => {
                r = 0xfa;
                g = 0x66;
                b = 0x07;
            }
            "hue" | "rainbow" => {
                effect = 0x06;
            }
            _ => {
                println!("Invalid input parameter!!!");
                return;
            }
        };
    }

    let data: Vec<u8> = vec![
        0xcc,   // HEADER
        0x16,   // HEADER
        effect, // EFFECT (static)
        0x02,   // SPEED
        0x01,   // BRIGHTNESS
        r,      // RED SECTION 1
        g,      // GREEN SECTION 1
        b,      // BLUE SECTION 1
        r,      // RED SECTION 2
        g,      // GREEN SECTION 2
        b,      // BLUE SECTION 2
        r,      // RED SECTION 3
        g,      // GREEN SECTION 3
        b,      // BLUE SECTION 3
        r,      // RED SECTION 4
        g,      // GREEN SECTION 4
        b,      // BLUE SECTION 4
        0x00,   // UNUSED
        0x00,   // WAVE MODE RTL
        0x00,   // WAVE MODE LTR
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
        0x00,   // UNUSED
    ];

    // Get all available devices
    let devices = match rusb::devices() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Failed to get available devices: {error}");
            return;
        }
    };

    // Find keyboard device
    let keyboard_device_option = devices.iter().find(|x| match x.device_descriptor() {
        Ok(value) => value.vendor_id() == VENDOR_ID && value.product_id() == PRODUCT_ID,
        Err(error) => {
            eprintln!("Failed to find keyboard: {error}");
            false
        }
    });

    // Check if keyboard device is valid
    let Some(keyboard_device) = keyboard_device_option else {
        eprintln!("Keyboard device not valid");
        return;
    };

    // Access keyboard device
    let handle = match keyboard_device.open() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Failed to access keyboard device: {error}");
            return;
        }
    };

    // Make sure we are able to write to keyboard device
    match handle.kernel_driver_active(0) {
        Ok(value) => {
            if value {
                match handle.detach_kernel_driver(0) {
                    Ok(value) => value,
                    Err(error) => {
                        eprintln!("Failed to set keybaord lightning: {error}");
                        return;
                    }
                }
            }
        }
        Err(error) => {
            eprintln!("Failed to set keybaord lightning: {error}");
            return;
        }
    }

    // Write data to keyboard device
    let transfered_bytes = match handle.write_control(
        0x21,   // bmRequestType
        0x09,   // bRequest
        0x03CC, // wValue
        0x00,   // wIndex
        &data,
        Duration::from_millis(1000),
    ) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Failed to write to keyboard device: {error}");
            return;
        }
    };

    // Amazing! The keyboard device should now have the color specified by the user.
    println!("Successfully updated the keyboard light ({transfered_bytes} bytes)");
}
