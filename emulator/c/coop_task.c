#include "sim.h"

#include "bricklib2/hal/system_timer/system_timer.h"
#include "bricklib2/os/coop_task.h"

static bool task_iteration_started;

__attribute__((weak)) uint32_t sim_get_task_interval(void) {
	return 0;
}

void coop_task_init(CoopTask *task, CoopTaskFunction function) {
	task->function = function;
	task->last_time = system_timer_get_ms();
}

void coop_task_tick(CoopTask *task) {
	if(!system_timer_is_time_elapsed_ms(task->last_time, sim_get_task_interval())) {
		return;
	}

	task->last_time = system_timer_get_ms();
	task_iteration_started = false;
	task->function();
}

bool sim_is_task_iteration_done(void) {
	const bool done = task_iteration_started;
	task_iteration_started = true;
	return done;
}

void coop_task_sleep_ms(const uint32_t sleep) {
	(void)sleep;
}
