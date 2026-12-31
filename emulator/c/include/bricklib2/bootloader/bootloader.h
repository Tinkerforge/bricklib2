#pragma once

#include_next "bricklib2/bootloader/bootloader.h"

extern const BootloaderFirmwareConfiguration sim_firmware_configuration;

#undef BOOTLOADER_FIRMWARE_CONFIGURATION_POINTER
#define BOOTLOADER_FIRMWARE_CONFIGURATION_POINTER (&sim_firmware_configuration)
