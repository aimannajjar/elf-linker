void _start() {

  char* hello = "Hello World\n";
  __asm__ volatile("syscall"
                   :
                   : "D"(1L), "S"(hello), "d"(12), "a"(1L),
                     "m"(*hello));

  // char hello[] = "Hello World\n";
  // __asm__ volatile("syscall"
  //                  :
  //                  : "D"(1L), "S"(hello), "d"(sizeof(hello) - 1), "a"(1L),
  //                    "m"(*(const char (*)[sizeof(hello)])hello));

  __asm__ volatile ("mov $4, %rdi; mov $0x3c, %eax; syscall");
}
