#include <stdint.h>

/* Baochip BIO special-register accessors. The BIO build reserves x17/x18/x20/
 * x21/x24/x26 and x31 from ordinary register allocation. */
static inline __attribute__((always_inline)) uint32_t pop_fifo1(void) {
    uint32_t value;
    __asm__ volatile ("mv %0, x17" : "=r"(value) :: "x17");
    return value;
}
static inline __attribute__((always_inline)) void push_fifo2(uint32_t value) {
    __asm__ volatile ("mv x18, %0" :: "r"(value) : "x18");
}
static inline __attribute__((always_inline)) void wait_quantum(void) {
    __asm__ volatile ("li x20, 0" ::: "x20");
}
static inline __attribute__((always_inline)) void set_gpio_mask(uint32_t value) {
    __asm__ volatile ("mv x26, %0" :: "r"(value) : "x26");
}
static inline __attribute__((always_inline)) void set_output_pins(uint32_t value) {
    __asm__ volatile ("mv x24, %0" :: "r"(value) : "x24");
}
static inline __attribute__((always_inline)) void write_gpio_pins(uint32_t value) {
    __asm__ volatile ("mv x21, %0" :: "r"(value) : "x21");
}

#define DIN_PIN     24u
#define WS_PIN      26u
#define BCLK_PIN    27u
#define DIN_MASK    (1u << DIN_PIN)
#define WS_MASK     (1u << WS_PIN)
#define BCLK_MASK   (1u << BCLK_PIN)
#define PIN_MASK    (DIN_MASK | WS_MASK | BCLK_MASK)
#define SLOT_BITS   32u
#define MAX_FRAMES  120000u

/* A slot is: delay bit, 16 MSB-first sample bits, 15 zero pad bits. */
static inline __attribute__((always_inline)) void emit_slot(uint32_t sample, uint32_t ws) {
    uint32_t shifted = (sample & 0xffffu) << 15;
    uint32_t ws_state = ws << WS_PIN;
    uint32_t state = ws_state;
    write_gpio_pins(state);
    for (uint32_t bit_index = 0; bit_index < SLOT_BITS; ++bit_index) {
        uint32_t data_bit = (shifted >> 31) & 1u;
        shifted <<= 1;
        state = ws_state | (data_bit << DIN_PIN);
        write_gpio_pins(state);
        wait_quantum();
        write_gpio_pins(state | BCLK_MASK);
        wait_quantum();
        write_gpio_pins(state);
    }
}

void main(void) {
    set_gpio_mask(PIN_MASK);
    set_output_pins(PIN_MASK);
    const uint32_t frames = pop_fifo1();
    if (frames == 0u || frames > MAX_FRAMES) {
        push_fifo2(0xBAD00001u);
        for (;;) wait_quantum();
    }

    for (uint32_t frame = 0u; frame < frames; ++frame) {
        const uint32_t left  = pop_fifo1() & 0xffffu;
        const uint32_t right = pop_fifo1() & 0xffffu;
        emit_slot(left, 0u);
        emit_slot(right, 1u);
    }

    write_gpio_pins(WS_MASK);
    push_fifo2(0xA0D10C01u);
    for (;;) wait_quantum();
}
