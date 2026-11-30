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

run-sdl:
    @echo -e "\n=> Running qemu with SDL backend"
    @qemu-system-{{ARCH}} -s -enable-kvm -m {{SYSTEM_RAM}} \
        -drive if=pflash,format=raw,readonly=on,file=./temp/OVMF.4m.fd \
        -drive format=raw,file=fat:rw:{{IMG_PATH}} \
        -serial stdio -display sdl,full-screen=on

run-gtk:
    @echo -e "\n=> Running qemu with GTK backend"
    @qemu-system-{{ARCH}} -s -enable-kvm -m {{SYSTEM_RAM}} \
        -drive if=pflash,format=raw,readonly=on,file=./temp/OVMF.4m.fd \
        -drive format=raw,file=fat:rw:{{IMG_PATH}} \
        -serial stdio -display gtk,full-screen=on

run-sdl-monitor:
    @echo -e "\n=> Running qemu [monitor mode] with SDL backend"
    @qemu-system-{{ARCH}} -s -enable-kvm -m {{SYSTEM_RAM}} \
        -drive if=pflash,format=raw,readonly=on,file=./temp/OVMF.4m.fd \
        -drive format=raw,file=fat:rw:{{IMG_PATH}} \
        -monitor stdio -display sdl,full-screen=on

run-gtk-monitor:
    @echo -e "\n=> Running qemu [monitor mode] with GTK backend"
    @qemu-system-{{ARCH}} -s -enable-kvm -m {{SYSTEM_RAM}} \
        -drive if=pflash,format=raw,readonly=on,file=./temp/OVMF.4m.fd \
        -drive format=raw,file=fat:rw:{{IMG_PATH}} \
        -monitor stdio -display gtk,full-screen=on

clean:
    rm -rf ./kernel/build
    cargo clean
