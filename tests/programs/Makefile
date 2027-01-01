CC := $(FREEBSD_CC)
TARGET := x86_64-unknown-freebsd
OUT := ../../target/test-programs

SOURCES := $(wildcard *.S)
BINARIES := $(patsubst %.S,$(OUT)/%,$(SOURCES))

.PHONY: all clean

all: $(BINARIES) $(OUT)/hello-no-phdr

$(OUT)/hello-no-phdr: hello.S no-phdr.ld
	mkdir -p $(OUT)
	$(CC) --target=$(TARGET) -fuse-ld=lld \
		-nostdlib -static \
		-Wl,-e,_start,-T,no-phdr.ld -o $@ $<

$(OUT)/files $(OUT)/paths $(OUT)/process: check.inc

$(OUT)/%: %.S
	mkdir -p $(OUT)
	$(CC) --target=$(TARGET) -fuse-ld=lld \
		-nostdlib -static -no-pie \
		-Wl,-e,_start -o $@ $<

clean:
	rm -rf $(OUT)
