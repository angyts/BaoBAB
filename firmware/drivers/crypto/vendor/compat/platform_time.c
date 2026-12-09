#include "daric_util.h"
#include "bounded_wait.h"
uint32_t HAL_GetTick(void) { return (uint32_t)baobab_now_ms(); }
void HAL_Delay(uint32_t ms) {
    uint64_t start = baobab_now_ms();
    if (ms > 1000u) baobab_vendor_fault(3, ms);
    for (uint32_t i = 0; i < 1000000u; ++i) {
        uint64_t now = baobab_now_ms();
        if (now < start) baobab_vendor_fault(3, ms);
        if (now - start >= ms) return;
    }
    baobab_vendor_fault(3, ms);
}
