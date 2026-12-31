#pragma once

#include_next <xmc_gpio.h>

// Level of an output
void sim_gpio_set(XMC_GPIO_PORT_t *port, uint8_t pin, bool high);

// Level of an input that is connected to something
void sim_gpio_drive(XMC_GPIO_PORT_t *port, uint8_t pin, bool high);

#define XMC_GPIO_SetOutputHigh(...) sim_gpio_set(__VA_ARGS__, true)
#define XMC_GPIO_SetOutputLow(...)  sim_gpio_set(__VA_ARGS__, false)
