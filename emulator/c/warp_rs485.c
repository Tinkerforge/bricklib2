// Replacement of bricklib2/warp/rs485.c, connected to src/meter.

#include "sim.h"
#include "sim_rs485.h"

#include "configs/config.h"
#include "configs/config_rs485.h"

#include "bricklib2/warp/modbus.h"
#include "bricklib2/warp/rs485.h"

SimRS485 sim_rs485;

RS485 rs485;

void rs485_init(void) {
	rs485.mode                          = MODE_MODBUS_MASTER_RTU;
	rs485.baudrate                      = 9600;
	rs485.parity                        = PARITY_NONE;
	rs485.wordlength                    = WORDLENGTH_8;
	rs485.stopbits                      = STOPBITS_1;
	rs485.duplex                        = DUPLEX_HALF;
	rs485.duplex_shift_setting          = 0x1;
	rs485.modbus_slave_address          = MODBUS_DEFAULT_SLAVE_ADDRESS;
	rs485.modbus_master_request_timeout = MODBUS_DEFAULT_MASTER_REQUEST_TIMEOUT;
	rs485.buffer_size_rx                = RS485_BUFFER_SIZE/2;

	ringbuffer_init(&rs485.ringbuffer_rx, rs485.buffer_size_rx, &rs485.buffer[0]);
	ringbuffer_init(&rs485.ringbuffer_tx, RS485_BUFFER_SIZE - rs485.buffer_size_rx, &rs485.buffer[rs485.buffer_size_rx]);

	modbus_init(&rs485);
}

void rs485_tick(void) {
	if((rs485.modbus_rtu.state_wire == MODBUS_RTU_WIRE_STATE_TX) && !rs485.modbus_rtu.tx_done) {
		uint8_t data;
		sim_rs485.tx_length = 0;
		while(ringbuffer_get(&rs485.ringbuffer_tx, &data)) {
			if(sim_rs485.tx_length < sizeof(sim_rs485.tx)) {
				sim_rs485.tx[sim_rs485.tx_length++] = data;
			}
		}
		rs485.modbus_rtu.tx_done = true;
	}

	if(sim_rs485.rx_length > 0) {
		for(uint16_t i = 0; i < sim_rs485.rx_length; i++) {
			ringbuffer_add(&rs485.ringbuffer_rx, sim_rs485.rx[i]);
		}
		sim_rs485.rx_length = 0;
		rs485.modbus_rtu.time_4_chars_ms = sim.time_ms;
	}

	modbus_update_rtu_wire_state_machine(&rs485);
}
