.PHONY: all

all: freestanding.o libc-nostart.o libc.o

freestanding.o: freestanding.c
	x86_64-unknown-linux-musl-gcc -c -o ./freestanding.o ./freestanding.c -ffreestanding -nostdlib -nostartfiles

libc-nostart.o: libc-nostart.c
	x86_64-unknown-linux-musl-gcc -c -o ./libc-nostart.o ./libc.c -static -nostartfiles

libc.o: libc.c
	x86_64-unknown-linux-musl-gcc -c -o ./libc.o ./libc.c -static

clean:
	rm libc.o libc-nostart.o freestanding.o
