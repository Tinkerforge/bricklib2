// Moves the GPIOs of the XMC1100 into normal memory.

#pragma once

#include_next <XMC1100.h>

#include "sim_core.h"

#define SIM_PERIPHERAL_SIZE  0x800
#define SIM_PERIPHERAL_COUNT 3

extern uint32_t sim_peripherals[SIM_PERIPHERAL_COUNT][SIM_PERIPHERAL_SIZE / sizeof(uint32_t)];

#undef PORT0_BASE
#undef PORT1_BASE
#undef PORT2_BASE

#define PORT0_BASE sim_peripherals[0]
#define PORT1_BASE sim_peripherals[1]
#define PORT2_BASE sim_peripherals[2]
