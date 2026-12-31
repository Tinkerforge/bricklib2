# Builds the virtual Bricklet for esp-emulator outside of the docker container.
# Include this after Makefile_Bricklet_CoMCU.mk.
.PHONY: emulator
all: emulator

emulator: make
	@if [ ! -f /.dockerenv ]; then \
		./emulator/build.py --skip-without-tools; \
	fi
