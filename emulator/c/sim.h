#pragma once

#include <stdint.h>
#include <stdbool.h>

// Keeps its value if the Bricklet resets.
#define SIM_PERSISTENT __attribute__((section("persistent")))

typedef struct {
	uint32_t time_ms;
	uint32_t uid;
	bool send_possible;
	bool reset_requested;
} Sim;

extern Sim sim;

void sim_send_message(const uint8_t *data, uint32_t length);

// Has to be implemented by the Bricklet. Same order as in main.c.
void sim_init(void);
void sim_tick(void);

// Can be implemented by the Bricklet: Time in ms between two iterations of a CoopTask
uint32_t sim_get_task_interval(void);
