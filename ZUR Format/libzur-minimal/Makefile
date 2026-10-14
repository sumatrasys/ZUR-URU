CC ?= gcc
CFLAGS ?= -Wall -Wextra -pedantic -std=c99 -O2 -Iinclude
AR ?= ar

all: libzur.a bin/zur-dump

libzur.a: src/libzur.o
	$(AR) rcs $@ $^

src/libzur.o: src/libzur.c include/libzur.h
	$(CC) $(CFLAGS) -c $< -o $@

bin/zur-dump: examples/zur-dump.c libzur.a
	@mkdir -p bin
	$(CC) $(CFLAGS) $< libzur.a -o $@

clean:
	rm -rf src/*.o *.a bin

.PHONY: all clean
