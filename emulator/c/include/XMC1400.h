// Moves the peripherals of the XMC1400 into normal memory.

#pragma once

#include_next <XMC1400.h>

#include "sim_core.h"

#define SIM_PERIPHERAL_SIZE  0x800
#define SIM_PERIPHERAL_COUNT 32

extern uint32_t sim_peripherals[SIM_PERIPHERAL_COUNT][SIM_PERIPHERAL_SIZE / sizeof(uint32_t)];

#undef PORT0_BASE
#undef PORT1_BASE
#undef PORT2_BASE
#undef PORT3_BASE
#undef PORT4_BASE
#undef CCU40_BASE
#undef CCU40_CC40_BASE
#undef CCU40_CC41_BASE
#undef CCU40_CC42_BASE
#undef CCU40_CC43_BASE
#undef CCU41_BASE
#undef CCU41_CC40_BASE
#undef CCU41_CC41_BASE
#undef CCU41_CC42_BASE
#undef CCU41_CC43_BASE
#undef CCU80_BASE
#undef CCU80_CC80_BASE
#undef CCU80_CC81_BASE
#undef CCU81_BASE
#undef CCU81_CC80_BASE
#undef CCU81_CC81_BASE
#undef VADC_BASE
#undef VADC_G0_BASE
#undef VADC_G1_BASE
#undef SHS0_BASE
#undef SCU_GENERAL_BASE
#undef USIC0_CH0_BASE
#undef USIC0_CH1_BASE
#undef USIC1_CH0_BASE
#undef USIC1_CH1_BASE

#define PORT0_BASE       sim_peripherals[0]
#define PORT1_BASE       sim_peripherals[1]
#define PORT2_BASE       sim_peripherals[2]
#define PORT3_BASE       sim_peripherals[3]
#define PORT4_BASE       sim_peripherals[4]
#define CCU40_BASE       sim_peripherals[5]
#define CCU40_CC40_BASE  sim_peripherals[6]
#define CCU40_CC41_BASE  sim_peripherals[7]
#define CCU40_CC42_BASE  sim_peripherals[8]
#define CCU40_CC43_BASE  sim_peripherals[9]
#define CCU41_BASE       sim_peripherals[10]
#define CCU41_CC40_BASE  sim_peripherals[11]
#define CCU41_CC41_BASE  sim_peripherals[12]
#define CCU41_CC42_BASE  sim_peripherals[13]
#define CCU41_CC43_BASE  sim_peripherals[14]
#define CCU80_BASE       sim_peripherals[15]
#define CCU80_CC80_BASE  sim_peripherals[16]
#define CCU80_CC81_BASE  sim_peripherals[17]
#define CCU81_BASE       sim_peripherals[18]
#define CCU81_CC80_BASE  sim_peripherals[19]
#define CCU81_CC81_BASE  sim_peripherals[20]
#define VADC_BASE        sim_peripherals[21]
#define VADC_G0_BASE     sim_peripherals[22]
#define VADC_G1_BASE     sim_peripherals[23]
#define SHS0_BASE        sim_peripherals[24]
#define SCU_GENERAL_BASE sim_peripherals[25]
#define USIC0_CH0_BASE   sim_peripherals[26]
#define USIC0_CH1_BASE   sim_peripherals[27]
#define USIC1_CH0_BASE   sim_peripherals[28]
#define USIC1_CH1_BASE   sim_peripherals[29]

#undef __NOP
#define __NOP()            __builtin_trap() // Only used to wait for the watchdog.
