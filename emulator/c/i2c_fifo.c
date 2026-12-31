// Replacement of bricklib2/hal/i2c_fifo/i2c_fifo.c, connected to src/i2c.rs.

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

#include "configs/config.h"

#include "bricklib2/hal/i2c_fifo/i2c_fifo.h"

// Return false if there is no device with this address.
bool sim_i2c_write(uint8_t address, uint8_t reg, const uint8_t *data, uint32_t length);
bool sim_i2c_read(uint8_t address, uint8_t reg, uint8_t *data, uint32_t length);

static uint8_t i2c_data[16];
static uint8_t i2c_data_length;

void i2c_fifo_init(I2CFifo *i2c_fifo) {
	i2c_fifo->state = I2C_FIFO_STATE_IDLE;
}

I2CFifoState i2c_fifo_next_state(I2CFifo *i2c_fifo) {
	return i2c_fifo->state;
}

void i2c_fifo_write_register(I2CFifo *i2c_fifo, const uint8_t reg, const uint16_t length, const uint8_t *data, const bool send_stop) {
	(void)send_stop;
	const bool ok = sim_i2c_write(i2c_fifo->address, reg, data, length);
	i2c_fifo->state = ok ? I2C_FIFO_STATE_WRITE_REGISTER_READY : I2C_FIFO_STATE_WRITE_REGISTER_ERROR;
}

void i2c_fifo_read_register(I2CFifo *i2c_fifo, const uint8_t reg, const uint32_t length) {
	const bool ok = sim_i2c_read(i2c_fifo->address, reg, i2c_data, length);
	i2c_data_length = length;
	i2c_fifo->state = ok ? I2C_FIFO_STATE_READ_REGISTER_READY : I2C_FIFO_STATE_READ_REGISTER_ERROR;
}

void i2c_fifo_read_direct(I2CFifo *i2c_fifo, const uint32_t length, const bool restart) {
	(void)restart;
	const bool ok = sim_i2c_read(i2c_fifo->address, 0, i2c_data, length);
	i2c_data_length = length;
	i2c_fifo->state = ok ? I2C_FIFO_STATE_READ_DIRECT_READY : I2C_FIFO_STATE_READ_DIRECT_ERROR;
}

uint8_t i2c_fifo_read_fifo(I2CFifo *i2c_fifo, uint8_t *buffer, const uint8_t buffer_length) {
	(void)i2c_fifo;
	const uint8_t length = i2c_data_length < buffer_length ? i2c_data_length : buffer_length;
	memcpy(buffer, i2c_data, length);
	return length;
}
