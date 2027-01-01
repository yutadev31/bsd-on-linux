CC := $(FREEBSD_CC)
TARGET := x86_64-unknown-freebsd
OUT := ../../target/test-programs

SOURCES := $(wildcard *.S)
BINARIES := $(patsubst %.S,$(OUT)/%,$(SOURCES))

.PHONY: all clean

all: $(BINARIES)

$(OUT)/%: %.S
	mkdir -p $(OUT)
	$(CC) --target=$(TARGET) -fuse-ld=lld \
		-nostdlib -static -no-pie \
		-Wl,-e,_start -o $@ $<

clean:
	rm -rf $(OUT)
