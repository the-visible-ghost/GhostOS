NAME := "GhostOS"
ARCH := "x86_64"

SYSTEM_RAM := "1G"

MODE := "debug"

IMG_PATH := "./sysroot/boot"
SYSROOT := "./sysroot"

BUILD_FLAGS := ""

bootloader:
    cargo build -p bootloader \
        --target {{ARCH}}-unknown-uefi \
        --config ./bootloader/.cargo/config.toml
    @cp ./target/{{ARCH}}-unknown-uefi/{{MODE}}/bootloader.efi \
        {{SYSROOT}}/boot/efi/boot/bootx64.efi

_entry:
    mkdir -p ./kernel/build
    nasm -f elf64 -o ./kernel/build/entry.o ./kernel/src/entry.asm

entry-krnl: _entry
    ld -static --emit-relocs -T ./kernel/linker.ld -o ./sysroot/boot/ghost-krnl ./kernel/build/entry.o

kernel: _entry
    cargo build -p kernel \
        --target {{ARCH}}-unknown-none \
        --config ./kernel/.cargo/config.toml
    @cp ./target/{{ARCH}}-unknown-none/{{MODE}}/kernel \
        {{SYSROOT}}/boot/ghost-krnl

bootloader-release:
    cargo build --release -p bootloader \
        --target {{ARCH}}-unknown-uefi \
        --config ./bootloader/.cargo/config.toml
    @cp ./target/{{ARCH}}-unknown-uefi/release/bootloader.efi \
        {{SYSROOT}}/boot/efi/boot/bootx64.efi

kernel-release: _entry
    cargo build --release -p kernel \
        --target {{ARCH}}-unknown-none \
        --config ./kernel/.cargo/config.toml
    @cp ./target/{{ARCH}}-unknown-none/release/kernel \
        {{SYSROOT}}/boot/ghost-krnl

build: bootloader kernel
build-release: bootloader-release kernel-release

run-debug:
    @echo -e "\n=> Running in qemu-system-x86_64 with debug mode"
    @qemu-system-{{ARCH}} --enable-kvm -m {{SYSTEM_RAM}} \
        -no-reboot -no-shutdown -d int,cpu_reset,guest_errors -D qemu.log \
        -drive if=pflash,format=raw,readonly=on,file=./temp/OVMF.4m.fd \
        -drive format=raw,file=fat:rw:{{IMG_PATH}} \
        -display gtk,zoom-to-fit=on,show-tabs=on,full-screen=on \
        -serial mon:stdio -serial vc -monitor vc

run:
    @echo -e "\n=> Running in qemu-system-x86_64"
    @qemu-system-{{ARCH}} --enable-kvm -m {{SYSTEM_RAM}} \
        -drive if=pflash,format=raw,readonly=on,file=./temp/OVMF.4m.fd \
        -drive format=raw,file=fat:rw:{{IMG_PATH}} \
        -display gtk,zoom-to-fit=on,show-tabs=on,full-screen=on \
        -serial mon:stdio -serial vc -monitor vc

clean:
    rm -rf ./kernel/build
    cargo clean
