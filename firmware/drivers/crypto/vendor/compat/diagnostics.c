/* Public fixture diagnostics only. Not enabled in firmware yet. */
#include <stdint.h>
#include "bounded_wait.h"

/* Rust provider must return normally and must not unwind. */
extern void baobab_vendor_log_format(const char *format);

int printf(const char *format, ...) {
    /* Preserve the format as a diagnostic identifier, not its arguments.
       Never interpret vendor-controlled format strings in Rust. */
    baobab_vendor_log_format(format);
    return 0;
}

_Noreturn void __assert_func(const char *file, int line,
                             const char *function, const char *expression) {
    baobab_vendor_log_format(file);
    baobab_vendor_log_format(function);
    baobab_vendor_log_format(expression);
    baobab_vendor_fault(5, (uint32_t)line);
}
