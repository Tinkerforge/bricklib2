from pathlib import Path
import argparse
import os
import re
import shutil
import subprocess
import sys
import tomllib

BRICKLIB2_DIR = Path(__file__).resolve().parent.parent
COMMON_DIR = BRICKLIB2_DIR / 'emulator'
RUST_TARGET = 'wasm32-unknown-unknown'

def run(command, **kwargs):
    if subprocess.run(command, **kwargs).returncode != 0:
        sys.exit(f"{command[0]} failed")

def find_missing_tools():
    missing = [x for x in ['clang', 'cargo', 'rustc'] if shutil.which(x) is None]

    if 'rustc' not in missing:
        target_dir = subprocess.check_output(['rustc', '--print', 'target-libdir', '--target', RUST_TARGET], text=True).strip()
        if not Path(target_dir).exists():
            missing.append(f'Rust target {RUST_TARGET}')

    return missing

def compile_firmware(emulator_dir, object_dir, chip, sources, include_dirs, defines):
    shutil.rmtree(object_dir, ignore_errors=True)
    object_dir.mkdir(parents=True)

    source_dir = emulator_dir.parent / 'src'
    series = chip[:5]

    include_args = [f'-I{x}' for x in [
        emulator_dir / 'c' / 'include',
        emulator_dir / 'c',
        COMMON_DIR / 'c' / 'include',
        COMMON_DIR / 'c',
        source_dir,
        *[source_dir / x for x in include_dirs],
        BRICKLIB2_DIR / 'xmclib' / 'CMSIS' / 'Include',
        BRICKLIB2_DIR / 'xmclib' / 'CMSIS' / 'Infineon' / f'{series}00_series' / 'Include',
        BRICKLIB2_DIR / 'xmclib' / 'XMCLib' / 'inc',
    ]]

    # Quoted includes prefer the directory of the source file, so these overrides have to be included first.
    override_args = []
    for include_dir in [COMMON_DIR / 'c' / 'include', emulator_dir / 'c' / 'include']:
        for header in sorted((include_dir / 'bricklib2').rglob('*.h')):
            override_args += ['-include', header.relative_to(include_dir)]

    objects = []

    # begin.c and end.c mark the memory that is restored when the Bricklet resets.
    for source in [
        COMMON_DIR / 'c' / 'begin.c',
        COMMON_DIR / 'c' / 'sim.c',
        COMMON_DIR / 'c' / 'coop_task.c',
        COMMON_DIR / 'c' / 'libc.c',
        COMMON_DIR / 'c' / 'peripherals.c',
        *sorted((emulator_dir / 'c').glob('*.c')),
        *[source_dir / x for x in sources],
        COMMON_DIR / 'c' / 'end.c',
    ]:
        obj = object_dir / f'{len(objects)}_{source.stem}.o'
        run([
            'clang', '--target=wasm32', '-ffreestanding', '-Os', '-w',
            '-Wno-error=return-type', '-Wno-error=return-mismatch', # For coop_task_yield
            f'-DUC_SERIES={series}', f'-D{chip}', '-DSTARTUP_SYSTEM_INIT_ALREADY_DONE',
            *[f'-D{x}' for x in defines],
            '-include', BRICKLIB2_DIR / 'hal' / 'system_timer' / 'system_timer.h',
            *override_args,
            *include_args,
            '-c', source, '-o', obj,
        ], cwd=object_dir) # Includes are searched in the current directory first
        objects.append(obj)

    sysroot = Path(subprocess.check_output(['rustc', '--print', 'sysroot'], text=True).strip())
    linker, = sysroot.glob('lib/rustlib/*/bin/rust-lld')
    firmware = object_dir / 'firmware.o'
    run([linker, '-flavor', 'wasm', '-r', '-o', firmware, *objects])

    return firmware

def build(emulator_dir, chip, sources, include_dirs=[], defines=[]):
    """
    Builds the firmware of a Bricklet as virtual part for esp-emulator.

    sources: Source files of the firmware that don't access the hardware, relative to software/src
    include_dirs: Additional include directories, relative to software/src
    """
    parser = argparse.ArgumentParser(description="Build the firmware as a virtual part for esp-emulator")
    parser.add_argument('--skip-without-tools', action='store_true', help="Don't fail if clang or Rust is not installed")
    args = parser.parse_args()

    build_dir = emulator_dir.parent / 'build'
    cargo_dir = build_dir / 'emulator' / 'cargo'
    # Same name as the .zbin
    output = build_dir / f'{emulator_dir.parent.parent.name}-firmware.wasm'
    package = tomllib.loads((emulator_dir / 'Cargo.toml').read_text())['package']['name']

    # Never leave a .wasm that does not match the .zbin next to it.
    output.unlink(missing_ok=True)

    missing = find_missing_tools()
    if len(missing) > 0:
        print(f"{'Skipping' if args.skip_without_tools else 'Unable to build'} {output.name}, not installed: {', '.join(missing)}")
        sys.exit(0 if args.skip_without_tools else 1)

    firmware = compile_firmware(emulator_dir, build_dir / 'emulator' / 'firmware', chip, sources, include_dirs, defines)

    cargo_home = os.environ.get('CARGO_HOME', Path.home() / '.cargo')
    # Paths of the PC must not end up in the .wasm.
    paths = {cargo_home: 'cargo', emulator_dir.parent / 'src' / 'bricklib2': 'bricklib2', emulator_dir: package, cargo_dir: 'target'}
    rustflags = ' '.join(f'--remap-path-prefix={path}={name}' for path, name in paths.items())
    env = dict(os.environ, FIRMWARE_OBJECT=str(firmware), RUSTFLAGS=rustflags)
    run(['cargo', 'build', '--release', '--locked', '--target', RUST_TARGET, '--target-dir', cargo_dir], cwd=emulator_dir, env=env)
    wasm = (cargo_dir / RUST_TARGET / 'release' / f'{package}.wasm').read_bytes()

    # Rust links with --allow-undefined, so missing functions become imports.
    undefined = [x.decode() for x in re.findall(rb'\x03env.(\w+)\x00', wasm, re.DOTALL)]
    if len(undefined) > 0:
        sys.exit(f"Undefined functions: {', '.join(undefined)}. Add the source file to emulator/build.py or the function to emulator/c")

    output.write_bytes(wasm)

    print(f"Created {output}")
