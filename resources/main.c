__asm__(
  ".intel_syntax noprefix\n"
  ".global _start\n"
  "_start:\n"
  "    lea     rdi, [rip + x]\n"
  "    mov     edi, dword ptr [rdi]\n"
  "    mov     rax, 60\n" // exit syscall
  "    syscall\n" 
  ".att_syntax prefix\n"
);
