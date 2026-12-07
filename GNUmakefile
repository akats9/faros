.PHONY: all run cargo-build clean distclean

OUTPUT := faros.iso
KERNEL := target/aarch64-unknown-none-softfloat/debug/kernel
LIMINE := third_party/limine
OVMF   ?= /opt/homebrew/opt/qemu/share/qemu/edk2-aarch64-code.fd

ARCH     ?= aarch64-unknown-none-softfloat
BINUTILS ?= aarch64-elf-

all: $(OUTPUT)

$(LIMINE):
	mkdir -p third_party
	curl -fL -o third_party/limine.tar.gz \
	  https://github.com/Limine-Bootloader/Limine/releases/latest/download/limine-binary.tar.gz
	tar -xzf third_party/limine.tar.gz -C third_party
	mv third_party/limine-binary $(LIMINE)

cargo-build:
	cargo build

$(KERNEL): cargo-build

$(OUTPUT): $(KERNEL) $(LIMINE) boot/limine.conf
	rm -rf iso_root
	mkdir -p iso_root/EFI/BOOT
	mkdir -p iso_root/boot/limine
	cp $(KERNEL) iso_root/boot/kernel
	cp $(LIMINE)/BOOTAA64.EFI iso_root/EFI/BOOT
	cp $(LIMINE)/limine-uefi-cd.bin iso_root/boot/limine/limine-uefi-cd.bin
	cp boot/limine.conf iso_root/boot/limine.conf
	xorriso -as mkisofs -R -r -J \
		--efi-boot boot/limine/limine-uefi-cd.bin \
		-efi-boot-part --efi-boot-image --protective-msdos-label \
		iso_root -o $(OUTPUT)

run: $(OUTPUT)
	qemu-system-aarch64 \
		-machine virt \
		-cpu cortex-a72 -m 512M \
		-bios $(OVMF) \
		-device ramfb \
		-cdrom $(OUTPUT) \
		-serial stdio

.PHONY: debug
debug: $(OUTPUT)
	qemu-system-aarch64 \
		-machine virt \
		-cpu cortex-a72 -m 512M \
		-bios $(OVMF) \
		-device ramfb \
		-cdrom $(OUTPUT) \
		-serial stdio \
		-monitor unix:/tmp/qemu-monitor-socket,server,nowait \
		-s -S

.PHONY: gdb
gdb: 
	RUST_GDB=$(BINUTILS)gdb rust-gdb \
		target/$(ARCH)/debug/kernel \
		-ex "target remote localhost:1234"

clean: 
	rm -rf iso_root $(OUTPUT)
	cargo clean

distclean: clean
	rm -rf third_party
