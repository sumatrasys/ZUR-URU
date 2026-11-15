# Project Architect: Saleesh (https://github.com/saleesh4u)
# Contact: https://github.com/saleesh4u

CC ?= gcc
CFLAGS ?= -Wall -Wextra -pedantic -std=c99 -O2 -Iinclude
AR ?= ar

OBJS = src/libzur.o src/archive_read_support_format_zur.o

all: libzur.a libzur.so bin/zur-dump

libzur.a: $(OBJS)
	$(AR) rcs $@ $^

libzur.so: $(OBJS)
	$(CC) -shared -fPIC $(CFLAGS) $^ -o $@

src/%.o: src/%.c include/libzur.h
	$(CC) $(CFLAGS) -fPIC -c $< -o $@

bin/zur-dump: examples/zur-dump.c libzur.a
	@mkdir -p bin
	$(CC) $(CFLAGS) $< libzur.a -o $@

clean:
	rm -rf src/*.o *.a *.so bin

.PHONY: all clean
