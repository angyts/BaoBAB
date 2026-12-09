/* Experimental compile-only adapter. Single serialized owner required. */
#include <stdint.h>
#include <stdbool.h>
#include <setjmp.h>
extern _Noreturn void baobab_vendor_fatal(uint32_t stage, uint32_t status);
#include "bounded_wait.h"

static jmp_buf boundary;
static bool active;
static bool quarantined;
static uint32_t fault_stage, fault_status;

/* Callback must be C-only: no Rust frames or resources requiring cleanup. */
int baobab_vendor_run(void (*operation)(void), uint32_t *stage, uint32_t *status) {
    if (!operation || !stage || !status || active || quarantined) return -2;
    *stage = *status = 0;
    if (setjmp(boundary) != 0) {
        active = false;
        *stage = fault_stage;
        *status = fault_status;
        return -1;
    }
    active = true;
    operation();
    active = false;
    return 0;
}

_Noreturn void baobab_vendor_fault(uint32_t stage, uint32_t status) {
    quarantined = true;
    fault_stage = stage;
    fault_status = status;
    if (active) longjmp(boundary, 1);
    baobab_vendor_fatal(stage, status);
}
