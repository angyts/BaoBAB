#ifndef BAOBAB_PLATFORM_H
#define BAOBAB_PLATFORM_H
#include <stdint.h>
/* Supplied by trusted HAL; no identity-mapped physical address assumptions. */
extern uintptr_t baobab_sce_ram, baobab_sce_ctrl, baobab_sce_sdma;
extern uintptr_t baobab_sce_hash, baobab_sce_pke, baobab_sce_aes, baobab_sce_alu;
#if defined(__riscv)
#define __DMB() __asm__ volatile("fence iorw, iorw" ::: "memory")
#define __DSB() __DMB()
#define __ISB() __asm__ volatile("fence.i" ::: "memory")
#elif defined(BAOBAB_HOST_SYNTAX_REVIEW)
/* Intentionally unresolved: syntax review only, never executable. */
void baobab_host_review_barrier(void);
#define asm __asm__
#define __DMB() baobab_host_review_barrier()
#define __DSB() baobab_host_review_barrier()
#define __ISB() baobab_host_review_barrier()
#else
#error "Unsupported architecture for manufacturer driver"
#endif
#endif
