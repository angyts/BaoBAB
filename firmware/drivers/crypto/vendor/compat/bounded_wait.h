#ifndef BAOBAB_BOUNDED_WAIT_H
#define BAOBAB_BOUNDED_WAIT_H
#include <stdint.h>
#include <stdbool.h>
/* Platform supplies monotonic milliseconds and a non-returning C-local
 * fault handler. Never unwind through Rust or resume a failed operation. */
uint64_t baobab_now_ms(void);
_Noreturn void baobab_vendor_fault(uint32_t stage, uint32_t status);
static inline void baobab_wait_bits(volatile uint32_t *reg, uint32_t mask,
                                    uint32_t stage) {
    uint64_t start = baobab_now_ms();
    for (uint32_t i = 0; i < 1000000u; ++i) {
        uint32_t status = *reg;
        if ((status & mask) == mask) return;
        uint64_t now = baobab_now_ms();
        if (now < start || now - start >= 1000u)
            baobab_vendor_fault(stage, status);
    }
    baobab_vendor_fault(stage, *reg);
}
#endif
