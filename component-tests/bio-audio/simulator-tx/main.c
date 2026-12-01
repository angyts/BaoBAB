#include <stdint.h>

#include "bio.h" /* Must be included first: provides BIO entry point and intrinsics. */

/*
 * BaoBAB BIO I2S TX simulator probe.
 *
 * BIO24/PC8  = DIN
 * BIO26/PC10 = WS/LRCLK
 * BIO27/PC11 = BCLK
 *
 * FIFO1:
 *   word 0: number of stereo frames (1..128)
 *   following words: one 16-bit sample in bits [31:16] per stereo frame
 *
 * Each sample is duplicated into left and right 32-bit slots:
 *   bit 0: I2S one-bit delay (0)
 *   bits 1..16: sample, MSB first
 *   bits 17..31: zero padding
 *
 * Timing strategy:
 *   1. Build all 64 GPIO words while BCLK is parked LOW.
 *   2. Emit them through one fixed 64-iteration loop.
 *   3. Each bit uses the same wait/write-low/wait/write-high sequence.
 *
 * This intentionally avoids sample shifting, nested slot loops, and
 * data-dependent calculations between BCLK edges. Actual timing must still
 * be qualified from the bio-sim GPIO trace before hardware use.
 */

#define DIN_PIN    24u
#define WS_PIN     26u
#define BCLK_PIN   27u
#define DIN_MASK   (1u << DIN_PIN)
#define WS_MASK    (1u << WS_PIN)
#define BCLK_MASK  (1u << BCLK_PIN)
#define PIN_MASK   (DIN_MASK | WS_MASK | BCLK_MASK)
#define SLOT_BITS  32u
#define FRAME_BITS 64u
#define MAX_FRAMES 128u

static inline __attribute__((always_inline))
uint32_t make_gpio_word(uint32_t sample, uint32_t bit_index)
{
    const uint32_t slot_position = bit_index & (SLOT_BITS - 1u);
    const uint32_t ws = (bit_index >= SLOT_BITS) ? 1u : 0u;
    uint32_t din = 0u;

    /* One delay bit, 16 MSB-first data bits, then 15 zero pad bits. */
    if (slot_position >= 1u && slot_position <= 16u) {
        din = (sample >> (16u - slot_position)) & 1u;
    }

    return (ws << WS_PIN) | (din << DIN_PIN);
}

void main(void)
{
    set_gpio_mask(PIN_MASK);
    set_output_pins(PIN_MASK);

    /* Establish a known idle state: BCLK LOW, DIN LOW, LRCLK HIGH. */
    write_gpio_pins(WS_MASK);
    wait_quantum();

    const uint32_t frames = pop_fifo1();
    if (frames == 0u || frames > MAX_FRAMES) {
        push_fifo2(0xBAD00001u);
        for (;;) {
            wait_quantum();
        }
    }

    uint32_t frame_pins[FRAME_BITS];

    for (uint32_t frame = 0u; frame < frames; ++frame) {
        /*
         * FIFO read and all per-bit arithmetic happen with BCLK LOW.
         * If FIFO1 is empty, the core waits here without stretching a HIGH
         * clock pulse. Once a sample arrives, prepare its complete frame.
         */
        const uint32_t sample_word = pop_fifo1();
        const uint32_t sample = (sample_word >> 16) & 0xFFFFu;

        for (uint32_t bit = 0u; bit < FRAME_BITS; ++bit) {
            frame_pins[bit] = make_gpio_word(sample, bit);
        }

        /*
         * Fixed instruction path for every bit. Only the precomputed GPIO
         * word changes; no shifts, slot branches, or sample-loop bookkeeping
         * occurs between the BCLK LOW and HIGH writes.
         */
        for (uint32_t bit = 0u; bit < FRAME_BITS; ++bit) {
            const uint32_t low_pins = frame_pins[bit];
            const uint32_t high_pins = low_pins | BCLK_MASK;

            wait_quantum();
            write_gpio_pins(low_pins);

            wait_quantum();
            write_gpio_pins(high_pins);
        }

        /* Complete the final falling edge and park BCLK LOW, LRCLK HIGH. */
        wait_quantum();
        write_gpio_pins(WS_MASK);
    }

    wait_quantum();
    write_gpio_pins(0u);
    push_fifo2(aclk_counter());

    for (;;) {
        wait_quantum();
    }
}
