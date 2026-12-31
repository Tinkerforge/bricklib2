#pragma once

// Instructions and interrupts don't exist in WebAssembly

#undef __DSB
#undef __ISB
#define __DSB()
#define __ISB()

#undef NVIC_EnableIRQ
#undef NVIC_DisableIRQ
#define NVIC_EnableIRQ(irq)
#define NVIC_DisableIRQ(irq)

void sim_system_reset(void);

#define NVIC_SystemReset() sim_system_reset()
