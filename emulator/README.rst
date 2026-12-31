Virtual Bricklets for esp-emulator
==================================

Runs the original firmware of a Bricklet as WebAssembly in
esp-emulator (https://github.com/espressif/esp-emulator). It is used to test
ESP32 firmwares without hardware, see software/test_runner/README.md in
esp32-firmware.

This directory contains everything that is the same for all Bricklets with
co-processor:

- src/: SPITFP protocol, bootloader functions, chip select and the Rust trait
  Hardware that is implemented by the Bricklets
- src/meter/, src/car.rs, src/i2c.rs, src/pcf85263.rs, src/wem.rs: Simulated
  devices that are used by several Bricklets
- c/: Time, GPIOs, EEPROM and bootloader functions for the C firmware. The
  headers in c/include/ replace the ones of XMCLib and libc
- c/i2c_fifo.c, c/warp_rs485.c, c/wem.c: Replacements for the files in bricklib2
  that access the hardware. Add them to build.py if the Bricklet needs them
- virtual_bricklet.py: Builds the .wasm
- emulator.mk: Adds the .wasm to make

clang and Rust with the wasm32-unknown-unknown target are needed for the build
(rustup target add wasm32-unknown-unknown). If they are not installed, make
only creates the .zbin.

Add a Bricklet
--------------

- Include emulator/emulator.mk in software/Makefile
- Create software/emulator/ with

  - build.py: Chip and source files. Leave out source files that only access
    the hardware
  - c/hardware.c: sim_init() and sim_tick() with the init and tick functions of
    main.c and a replacement for each function that accesses the hardware
  - src/lib.rs: Implementation of Hardware with the simulated hardware, the
    inputs and the shown state

- Add it to PRODUCTS in software/test_runner/testbox/emulated_products.py in
  esp32-firmware

The state has to contain all inputs. Tests are skipped if they need an input
that is not there.

If a Bricklet has more than one hardware version, implement set_variant(). The
variant is part of PRODUCTS, see evse-v2-bricklet.

real-time-clock-v2-bricklet and nfc-bricklet are small examples.
evse-v2-bricklet also simulates peripherals like PWM, ADC and RS485.

CoopTask
--------

WebAssembly can't switch stacks, so a CoopTask runs until it is done:

- By default, coop_task_yield() returns from the function that called it, after
  one iteration of the endless loop of the task. This works if the simulated
  hardware always answers immediately
- With the define SIM_COOP_TASK_NESTED, coop_task_yield() runs the rest of the
  firmware instead. c/wem.c uses it for the SD card
