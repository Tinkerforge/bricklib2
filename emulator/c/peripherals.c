// Functions of XMCLib that have no effect in the simulation. Bricklets can replace them.

#include <stdint.h>

#include "xmc_ccu4.h"
#include "xmc_usic.h"
#include "xmc_vadc.h"

#if UC_SERIES == XMC14
#include "xmc_ccu8.h"

__attribute__((weak)) void XMC_CCU8_Init(XMC_CCU8_MODULE_t *const module, const XMC_CCU8_SLICE_MCMS_ACTION_t mcs_action) {
	(void)module;
	(void)mcs_action;
}

__attribute__((weak)) void XMC_CCU8_SLICE_CompareInit(XMC_CCU8_SLICE_t *const slice, const XMC_CCU8_SLICE_COMPARE_CONFIG_t *const config) {
	(void)slice;
	(void)config;
}

__attribute__((weak)) void XMC_CCU8_SLICE_SetTimerCompareMatch(XMC_CCU8_SLICE_t *const slice, const XMC_CCU8_SLICE_COMPARE_CHANNEL_t channel, const uint16_t compare_val) {
	(void)slice;
	(void)channel;
	(void)compare_val;
}

__attribute__((weak)) void XMC_CCU8_SLICE_SetTimerPeriodMatch(XMC_CCU8_SLICE_t *const slice, const uint16_t period_val) {
	(void)slice;
	(void)period_val;
}

#endif

__attribute__((weak)) XMC_USIC_CH_STATUS_t XMC_USIC_CH_SetBaudrate(XMC_USIC_CH_t *const channel, uint32_t rate, uint32_t oversampling) {
	(void)channel;
	(void)rate;
	(void)oversampling;
	return XMC_USIC_CH_STATUS_OK;
}

__attribute__((weak)) void XMC_VADC_GLOBAL_Init(XMC_VADC_GLOBAL_t *const global_ptr, const XMC_VADC_GLOBAL_CONFIG_t *config) {
	(void)global_ptr;
	(void)config;
}

__attribute__((weak)) void XMC_VADC_GLOBAL_InputClassInit(XMC_VADC_GLOBAL_t *const global_ptr, const XMC_VADC_GLOBAL_CLASS_t config, const XMC_VADC_GROUP_CONV_t conv_type, const uint32_t set_num) {
	(void)global_ptr;
	(void)config;
	(void)conv_type;
	(void)set_num;
}

__attribute__((weak)) void XMC_VADC_GLOBAL_StartupCalibration(XMC_VADC_GLOBAL_t *const global_ptr) {
	(void)global_ptr;
}

__attribute__((weak)) void XMC_VADC_GLOBAL_BackgroundInit(XMC_VADC_GLOBAL_t *const global_ptr, const XMC_VADC_BACKGROUND_CONFIG_t *config) {
	(void)global_ptr;
	(void)config;
}

__attribute__((weak)) void XMC_VADC_GLOBAL_SHS_EnableAcceleratedMode(XMC_VADC_GLOBAL_SHS_t *const shs_ptr, XMC_VADC_GROUP_INDEX_t group_num) {
	(void)shs_ptr;
	(void)group_num;
}

#if UC_SERIES != XMC11
__attribute__((weak)) void XMC_VADC_GROUP_Init(XMC_VADC_GROUP_t *const group_ptr, const XMC_VADC_GROUP_CONFIG_t *config) {
	(void)group_ptr;
	(void)config;
}

__attribute__((weak)) void XMC_VADC_GROUP_ChannelInit(XMC_VADC_GROUP_t *const group_ptr, const uint32_t ch_num, const XMC_VADC_CHANNEL_CONFIG_t *config) {
	(void)group_ptr;
	(void)ch_num;
	(void)config;
}

__attribute__((weak)) void XMC_VADC_GROUP_SetPowerMode(XMC_VADC_GROUP_t *const group_ptr, const XMC_VADC_GROUP_POWERMODE_t power_mode) {
	(void)group_ptr;
	(void)power_mode;
}
#endif

__attribute__((weak)) void XMC_CCU4_Init(XMC_CCU4_MODULE_t *const module, const XMC_CCU4_SLICE_MCMS_ACTION_t mcs_action) {
	(void)module;
	(void)mcs_action;
}

__attribute__((weak)) void XMC_CCU4_SLICE_CompareInit(XMC_CCU4_SLICE_t *const slice, const XMC_CCU4_SLICE_COMPARE_CONFIG_t *const config) {
	(void)slice;
	(void)config;
}

__attribute__((weak)) void XMC_CCU4_SLICE_ConfigureEvent(XMC_CCU4_SLICE_t *const slice, const XMC_CCU4_SLICE_EVENT_t event, const XMC_CCU4_SLICE_EVENT_CONFIG_t *const config) {
	(void)slice;
	(void)event;
	(void)config;
}

__attribute__((weak)) void XMC_CCU4_SLICE_StartConfig(XMC_CCU4_SLICE_t *const slice, const XMC_CCU4_SLICE_EVENT_t event, const XMC_CCU4_SLICE_START_MODE_t start_mode) {
	(void)slice;
	(void)event;
	(void)start_mode;
}

__attribute__((weak)) void XMC_CCU4_SLICE_SetInterruptNode(XMC_CCU4_SLICE_t *const slice, const XMC_CCU4_SLICE_IRQ_ID_t event, const XMC_CCU4_SLICE_SR_ID_t sr) {
	(void)slice;
	(void)event;
	(void)sr;
}
