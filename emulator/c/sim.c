#include "sim.h"

#include <string.h>

#include "configs/config.h"
#include "xmc_gpio.h"

#include "bricklib2/bootloader/bootloader.h"
#include "bricklib2/hal/system_timer/system_timer.h"

#include "communication.h"

SIM_PERSISTENT Sim sim;
SIM_PERSISTENT uint32_t sim_eeprom[4][64];

const BootloaderFirmwareConfiguration sim_firmware_configuration = {
	.firmware_version  = (FIRMWARE_VERSION_MAJOR << 16) | (FIRMWARE_VERSION_MINOR << 8) | FIRMWARE_VERSION_REVISION,
	.device_identifier = BOOTLOADER_DEVICE_IDENTIFIER,
};

const uint8_t sim_fw_version[3] = {FIRMWARE_VERSION_MAJOR, FIRMWARE_VERSION_MINOR, FIRMWARE_VERSION_REVISION};
const uint16_t sim_device_identifier = BOOTLOADER_DEVICE_IDENTIFIER;

uint32_t sim_peripherals[SIM_PERIPHERAL_COUNT][SIM_PERIPHERAL_SIZE / sizeof(uint32_t)];

BootloaderStatus bootloader_status;

uint8_t sim_handle_message(const void *message, void *response) {
	return handle_message(message, response);
}

// GPIO

// Pins that are connected to something. The others follow their pull resistor.
static uint32_t sim_gpio_driven[SIM_PERIPHERAL_COUNT];

void sim_gpio_drive(XMC_GPIO_PORT_t *port, uint8_t pin, bool high) {
	sim_gpio_driven[((uint32_t)port - (uint32_t)sim_peripherals) / SIM_PERIPHERAL_SIZE] |= 1UL << pin;
	sim_gpio_set(port, pin, high);
}

void sim_gpio_set(XMC_GPIO_PORT_t *port, uint8_t pin, bool high) {
	volatile uint32_t *in = (volatile uint32_t *)&port->IN;

	if(high) {
		*in |= 1UL << pin;
	} else {
		*in &= ~(1UL << pin);
	}
}

void XMC_GPIO_Init(XMC_GPIO_PORT_t *const port, const uint8_t pin, const XMC_GPIO_CONFIG_t *const config) {
	if(config->mode >= XMC_GPIO_MODE_OUTPUT_PUSH_PULL) {
		sim_gpio_set(port, pin, config->output_level == XMC_GPIO_OUTPUT_LEVEL_HIGH);
	} else if((sim_gpio_driven[((uint32_t)port - (uint32_t)sim_peripherals) / SIM_PERIPHERAL_SIZE] & (1UL << pin)) == 0) {
		if(config->mode == XMC_GPIO_MODE_INPUT_PULL_UP) {
			sim_gpio_set(port, pin, true);
		} else if(config->mode == XMC_GPIO_MODE_INPUT_PULL_DOWN) {
			sim_gpio_set(port, pin, false);
		}
	}
}

// Timer

uint32_t system_timer_get_ms(void) {
	return sim.time_ms;
}

bool system_timer_is_time_elapsed_ms(const uint32_t start_measurement, const uint32_t time_to_be_elapsed) {
	return (uint32_t)(sim.time_ms - start_measurement) >= time_to_be_elapsed;
}

void system_timer_sleep_ms(const uint32_t sleep) {
	sim.time_ms += sleep;
}

// Bootloader

void sim_system_reset(void) {
	sim.reset_requested = true;
}

uint32_t bootloader_get_uid(void) {
	return sim.uid;
}

void bootloader_read_eeprom_page(const uint32_t page_num, uint32_t *data) {
	memcpy(data, sim_eeprom[page_num], sizeof(sim_eeprom[page_num]));
}

bool bootloader_write_eeprom_page(const uint32_t page_num, uint32_t *data) {
	memcpy(sim_eeprom[page_num], data, sizeof(sim_eeprom[page_num]));
	return true;
}

bool bootloader_spitfp_is_send_possible(SPITFP *st) {
	(void)st;
	return sim.send_possible;
}

void bootloader_spitfp_send_ack_and_message(BootloaderStatus *status, uint8_t *data, const uint8_t length) {
	(void)status;
	sim_send_message(data, length);
	sim.send_possible = false;
}
