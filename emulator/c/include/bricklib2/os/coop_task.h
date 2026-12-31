// WebAssembly can't switch stacks. The simulated hardware answers immediately, so a task never has to wait.
// Every time the task runs, it does one iteration of its endless loop.

#ifndef COOP_TASK_H
#define COOP_TASK_H

#include <stdint.h>
#include <stdbool.h>

typedef void (*CoopTaskFunction)(void);

typedef struct {
	CoopTaskFunction function;
	uint32_t last_time;
} CoopTask;

#ifdef SIM_COOP_TASK_NESTED
// For tasks that wait for the rest of the firmware: Run it from within the task.
void sim_coop_task_yield(void);

#define coop_task_yield() sim_coop_task_yield()
#else
bool sim_is_task_iteration_done(void);

#define coop_task_yield() if(sim_is_task_iteration_done()) return
#endif

void coop_task_sleep_ms(const uint32_t sleep);
void coop_task_init(CoopTask *task, CoopTaskFunction function);
void coop_task_tick(CoopTask *task);

#endif
