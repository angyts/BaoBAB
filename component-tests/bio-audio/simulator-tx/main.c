#include <stdint.h>

#include "bio.h" /* Must be included first: provides BIO entry point and intrinsics. */

/*
 * BaoBAB BIO I2S TX simulator probe.
 * BIO24/PC8 = DIN, BIO26/PC10 = WS/LRCLK, BIO27/PC11 = BCLK.
 *
 * FIFO1: frame count (1..64), then 16-bit samples in bits [31:16].
 * Each sample is duplicated into left and right 32-bit slots:
 * one I2S delay bit, 16 MSB-first sample bits, 15 zero pad bits.
 *
 * This is deliberately a simulator probe. Timing claims are accepted only
 * after inspecting the RTL simulator's GPIO trace.
 */

#define DIN_PIN   24u
#define WS_PIN    26u
#define BCLK_PIN  27u
#define DIN_MASK  (1u << DIN_PIN)
#define WS_MASK   (1u << WS_PIN)
#define BCLK_MASK (1u << BCLK_PIN)
#define PIN_MASK  (DIN_MASK | WS_MASK | BCLK_MASK)
#define MAX_FRAMES 128u

static inline __attribute__((always_inline))
void emit_bit(uint32_t bit, uint32_t ws)
{
    /* The data value never selects a branch: zero and one use same path. */
    const uint32_t pins = ((ws & 1u) << WS_PIN) | ((bit & 1u) << DIN_PIN);

    /*
     * Materialize both GPIO words before the first quantum wait. The +r
     * operands force the compiler to have both values ready at this point;
     * the memory clobber prevents memory-visible GPIO operations from being
     * moved across this compiler barrier.
     */
    uint32_t low_pins = pins;
    uint32_t high_pins = pins | BCLK_MASK;
    __asm__ volatile(
        ""
        : "+r"(low_pins), "+r"(high_pins)
        :
        : "memory"
    );

    /* Establish DIN/WS while BCLK is low, then raise BCLK on next quantum. */
    wait_quantum();
    write_gpio_pins(low_pins);

    wait_quantum();
    write_gpio_pins(high_pins);
}

static inline __attribute__((always_inline))
void emit_slot(uint32_t sample, uint32_t ws)
{
    emit_bit(0u, ws); /* Philips I2S one-bit delay */
    for (uint32_t i = 0; i < 16u; ++i) {
        emit_bit((sample >> 31) & 1u, ws);
        sample <<= 1;
    }
    for (uint32_t i = 0; i < 15u; ++i) {
        emit_bit(0u, ws);
    }
}

void main(void)
{
    set_gpio_mask(PIN_MASK);
    set_output_pins(PIN_MASK);
    /*
     * Idle with WS HIGH so the first left-slot transition (HIGH -> LOW)
     * occurs before its I2S delay bit. Starting with WS already LOW omits
     * the initial channel transition and shifts the first slot boundary.
     */
    write_gpio_pins(WS_MASK);
    /* Commit the initial WS-high idle state before starting the first slot. */
    wait_quantum();

    const uint32_t frames = pop_fifo1();
    if (frames == 0u || frames > MAX_FRAMES) {
        push_fifo2(0xBAD00001u);
        for (;;) wait_quantum();
    }

    for (uint32_t frame = 0; frame < frames; ++frame) {
        const uint32_t sample = pop_fifo1();
        emit_slot(sample, 0u); /* WS low = left */
        emit_slot(sample, 1u); /* WS high = right */

        /*
         * Finish the right-slot final bit before requesting the next sample.
         * Park BCLK low while keeping WS high and DIN low. If FIFO1 is empty,
         * the core waits in a safe clock state instead of stretching BCLK HIGH.
         *
         * On the next frame, the first left delay bit changes WS low while
         * BCLK is already low, then raises BCLK one quantum later. This keeps
         * the falling-edge WS transition and the one-bit I2S delay.
         */
        wait_quantum();
        write_gpio_pins(WS_MASK);
    }

    wait_quantum();
    write_gpio_pins(0u);
    push_fifo2(aclk_counter());

    for (;;) wait_quantum();
}
