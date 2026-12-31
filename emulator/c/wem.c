// Replacement of the parts of bricklib2/warp/wem that access the hardware, connected to src/wem.rs.
// Build it with SIM_COOP_TASK_NESTED.

#include "sim.h"
#include "sim_wem.h"

#include "configs/config.h"

#include "xmc_rtc.h"

#include "bricklib2/hal/system_timer/system_timer.h"
#include "bricklib2/warp/wem/data_storage.h"
#include "bricklib2/warp/wem/sd.h"
#include "bricklib2/warp/wem/sdmmc.h"
#include "bricklib2/warp/wem/voltage.h"

#include "communication.h"

#define SD_CARD_SECTOR_COUNT (15333376UL / 1024 - 1) // 8 GB

// voltage.c

Voltage voltage;

// date_time.c

typedef struct {
	uint32_t year;
	uint32_t month;
	uint32_t day;
	uint32_t hour;
	uint32_t minute;
	uint32_t second;
	uint32_t weekday;
} SimDateTime;

void sim_rtc_get(SimDateTime *time);
void sim_rtc_set(const SimDateTime *time);

void XMC_RTC_GetTime(XMC_RTC_TIME_t *const time) {
	SimDateTime now;
	sim_rtc_get(&now);

	time->year       = now.year;
	time->month      = now.month - 1;
	time->days       = now.day - 1;
	time->hours      = now.hour;
	time->minutes    = now.minute;
	time->seconds    = now.second;
	time->daysofweek = now.weekday;
}

void XMC_RTC_SetTime(const XMC_RTC_TIME_t *const time) {
	const SimDateTime new_time = {
		.year    = time->year,
		.month   = time->month + 1,
		.day     = time->days + 1,
		.hour    = time->hours,
		.minute  = time->minutes,
		.second  = time->seconds,
		.weekday = time->daysofweek,
	};

	sim_rtc_set(&new_time);
}

// sdmmc.c

SDMMC sdmmc;

bool sim_sd_card_is_inserted(void);
bool sim_sd_card_is_empty(void);
void sim_sd_card_read(uint32_t sector, uint8_t *data);
void sim_sd_card_write(uint32_t sector, const uint8_t *data);

SDMMCError sdmmc_init(void) {
	if(!sim_sd_card_is_inserted()) {
		return SDMMC_ERROR_INIT_CMD0;
	}

	memset(&sdmmc, 0, sizeof(SDMMC));
	sdmmc.type                 = SDMMC_TYPE_SD2 | SDMMC_TYPE_BLOCK;
	sdmmc.csd_v2.dev_size_low  = SD_CARD_SECTOR_COUNT & 0xFFFF;
	sdmmc.csd_v2.dev_size_high = SD_CARD_SECTOR_COUNT >> 16;
	memcpy(sdmmc.cid.product_name, "SIMSD", sizeof(sdmmc.cid.product_name));

	// If the firmware has to format the SD card, it only uses it after the next restart.
	if(sim_sd_card_is_empty()) {
		lfs_format(&sd.lfs, &sd.lfs_config);
	}

	return SDMMC_ERROR_OK;
}

SDMMCError sdmmc_read_block(uint32_t sector, uint8_t *data) {
	if(!sim_sd_card_is_inserted()) {
		return SDMMC_ERROR_READ_BLOCK_TIMEOUT;
	}

	sim_sd_card_read(sector, data);
	return SDMMC_ERROR_OK;
}

SDMMCError sdmmc_write_block(uint32_t sector, const uint8_t *data) {
	if(!sim_sd_card_is_inserted()) {
		return SDMMC_ERROR_WRITE_BLOCK_TIMEOUT;
	}

	sim_sd_card_write(sector, data);
	return SDMMC_ERROR_OK;
}

void sdmmc_spi_deinit(void) {}

// Endless loop of sd_tick_task in sd.c

extern bool sd_lfs_format;

void sd_init_task(void);
void sd_tick_task_handle_wallbox_data(void);
void sd_tick_task_handle_wallbox_daily_data(void);
void sd_tick_task_handle_energy_manager_data(void);
void sd_tick_task_handle_energy_manager_daily_data(void);
void sd_tick_task_handle_storage(void);

void sim_coop_task_yield(void) {
	// Every yield takes one ms. This is about the time the real SD card needs for a block.
	sim.time_ms++;
	sim.send_possible = true;
	communication_tick();
}

static void sim_sd_tick(void) {
	if(sd_lfs_format) {
		sd.sd_rw_error_count = 1000;
	}

	if(sd.sd_rw_error_count > 10) {
		lfs_unmount(&sd.lfs);

		sd.sd_rw_error_count = 0;
		sd.sdmmc_init_last   = system_timer_get_ms() - 1001;
		sd.sd_status         = SDMMC_ERROR_COUNT_TO_HIGH;
		sd.lfs_status        = SDMMC_ERROR_COUNT_TO_HIGH;
	}

	if((sd.sdmmc_init_last != 0) && system_timer_is_time_elapsed_ms(sd.sdmmc_init_last, 1000)) {
		sd_init_task();
	}

	if((sd.sd_status == SDMMC_ERROR_OK) && (sd.lfs_status == LFS_ERR_OK)) {
		sd_tick_task_handle_wallbox_data();
		sd_tick_task_handle_wallbox_daily_data();
		sd_tick_task_handle_energy_manager_data();
		sd_tick_task_handle_energy_manager_daily_data();
		sd_tick_task_handle_storage();
	}
}

void sim_wem_init(void) {
	voltage.value = 24000;

	sd.sd_status       = 0xFFFFFFFF;
	sd.lfs_status      = 0xFFFFFFFF;
	sd.sdmmc_init_last = 1;
}

void sim_wem_tick(void) {
	sim_sd_tick();
}
