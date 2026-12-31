#pragma once

#include_next <xmc_ccu4.h>

// There is no shadow transfer.
#define XMC_CCU4_SLICE_GetTimerCompareMatch(slice) ((uint16_t)(slice)->CRS)
