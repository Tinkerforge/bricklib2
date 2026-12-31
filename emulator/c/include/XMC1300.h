// Moves the peripherals of the XMC1300 into normal memory.

#pragma once

#include_next <XMC1300.h>

#include "sim_core.h"

#define SIM_PERIPHERAL_SIZE  0x800
#define SIM_PERIPHERAL_COUNT 8

extern uint32_t sim_peripherals[SIM_PERIPHERAL_COUNT][SIM_PERIPHERAL_SIZE / sizeof(uint32_t)];

#undef PORT0_BASE
#undef PORT1_BASE
#undef PORT2_BASE
#undef CCU40_BASE
#undef CCU40_CC40_BASE
#undef CCU40_CC41_BASE
#undef CCU40_CC42_BASE
#undef CCU40_CC43_BASE

#define PORT0_BASE      sim_peripherals[0]
#define PORT1_BASE      sim_peripherals[1]
#define PORT2_BASE      sim_peripherals[2]
#define CCU40_BASE      sim_peripherals[3]
#define CCU40_CC40_BASE sim_peripherals[4]
#define CCU40_CC41_BASE sim_peripherals[5]
#define CCU40_CC42_BASE sim_peripherals[6]
#define CCU40_CC43_BASE sim_peripherals[7]
