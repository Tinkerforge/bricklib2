#pragma once

#include <stdint.h>

// Frames between the firmware and src/meter
typedef struct {
	uint16_t tx_length;
	uint8_t tx[256];
	uint16_t rx_length;
	uint8_t rx[256];
} SimRS485;

extern SimRS485 sim_rs485;
