/*
 * BaoBAB BIO I2S TX phase-balanced simulator candidate.
 *
 * Candidate only: not yet run through the complete Verilator regression.
 * Do not install or flash this as a hardware driver.
 *
 * FIFO1 format for the 45-case simulator matrix:
 *   word 0: frame_count (1..128)
 *   following words: one unsigned 16-bit PCM sample in bits [31:16]
 *   per frame. The mono sample is duplicated into the left and right slots.
 *
 * A later Xous integration must either send one mono FIFO word per frame or
 * use a separately validated stereo variant. The current Xous wrapper sends
 * two identical words per frame, so it does not yet match this simulator ABI.
 */

#include <stdint.h>
#include "bio.h"

#define DIN_PIN 24u
#define WS_PIN 26u
#define BCLK_PIN 27u
#define DIN_MASK (1u << DIN_PIN)
#define WS_MASK (1u << WS_PIN)
#define BCLK_MASK (1u << BCLK_PIN)
#define PIN_MASK (DIN_MASK | WS_MASK | BCLK_MASK)
#define SLOT_BITS 32u
#define FRAME_BITS 64u
#define EDGE_COUNT (FRAME_BITS * 2u)
#define MAX_FRAMES 128u

static inline __attribute__((always_inline))
uint32_t make_gpio_word(uint32_t sample, uint32_t bit_index)
{
    const uint32_t slot_position = bit_index & (SLOT_BITS - 1u);
    const uint32_t ws = (bit_index >= SLOT_BITS) ? 1u : 0u;
    uint32_t din = 0u;

    // Position zero is the Philips-I2S one-BCLK delay. Positions 1..16
    // carry the signed 16-bit sample MSB-first; positions 17..31 are zero.
    if (slot_position >= 1u && slot_position <= 16u) {
        din = (sample >> (16u - slot_position)) & 1u;
    }
    return (ws << WS_PIN) | (din << DIN_PIN);
}

void main(void)
{
    set_gpio_mask(PIN_MASK);
    set_output_pins(PIN_MASK);
    write_gpio_pins(WS_MASK); // BCLK=0, DIN=0, WS=1
    wait_quantum();

    const uint32_t frames = pop_fifo1();
    if (frames == 0u || frames > MAX_FRAMES) {
        push_fifo2(0xBAD00001u);
        for (;;) wait_quantum();
    }

    uint32_t edge_words[EDGE_COUNT];
    for (uint32_t frame = 0u; frame < frames; ++frame) {
        // The regression protocol supplies one mono sample per stereo frame.
        const uint32_t sample_word = pop_fifo1();
        const uint32_t sample = (sample_word >> 16) & 0xFFFFu;
        write_gpio_pins(make_gpio_word(sample, 0u));

        // Precompute 128 GPIO states (high then next-bit low). No sample
        // arithmetic or data-dependent branch executes in the output loop.
        for (uint32_t bit = 0u; bit < FRAME_BITS; ++bit) {
            const uint32_t current = make_gpio_word(sample, bit);
            const uint32_t next_low = (bit + 1u < FRAME_BITS)
                ? make_gpio_word(sample, bit + 1u)
                : 0u;
            edge_words[2u * bit] = current | BCLK_MASK;
            edge_words[2u * bit + 1u] = next_low;
        }

        // Identical instruction path for each half-cycle. GPIO interval
        // widths still require validation in the BIO RTL simulator.
        for (uint32_t edge = 0u; edge < EDGE_COUNT; ++edge) {
            const uint32_t pins = edge_words[edge];
            wait_quantum();
            write_gpio_pins(pins);
        }
    }

    wait_quantum();
    write_gpio_pins(0u);
    push_fifo2(aclk_counter());
    for (;;) wait_quantum();
}
