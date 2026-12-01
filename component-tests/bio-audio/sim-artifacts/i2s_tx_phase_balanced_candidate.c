/*
 * BaoBAB BIO I2S TX phase-balanced simulator candidate.
 *
 * Candidate only: not yet built by bio-sim's official Zig pipeline or run in
 * Verilator. Do not install or flash this as a hardware driver yet.
 *
 * FIFO1 format matches the current Xous wrapper:
 *   frame_count, then left_sample, right_sample for every stereo frame.
 *
 * It precomputes 128 ordered GPIO edge states per frame, then emits them with
 * one common load/wait/write/increment/branch loop so all BCLK half-cells use
 * the same instruction path. The precomputed edge loop is the timing probe;
 * FIFO and sample-format integration still needs full regression validation.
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
uint32_t make_gpio_word(uint32_t left, uint32_t right, uint32_t bit_index)
{
    const uint32_t slot_position = bit_index & (SLOT_BITS - 1u);
    const uint32_t ws = (bit_index >= SLOT_BITS) ? 1u : 0u;
    const uint32_t sample = (ws != 0u) ? right : left;
    uint32_t din = 0u;

    // Position zero is the standard Philips-I2S one-BCLK delay. The
    // following 16 positions carry the signed 16-bit sample MSB first.
    if (slot_position >= 1u && slot_position <= 16u) {
        din = (sample >> (16u - slot_position)) & 1u;
    }
    return (ws << WS_PIN) | (din << DIN_PIN);
}

void main(void)
{
    set_gpio_mask(PIN_MASK);
    set_output_pins(PIN_MASK);
    write_gpio_pins(WS_MASK);
    wait_quantum();

    const uint32_t frames = pop_fifo1();
    if (frames == 0u || frames > MAX_FRAMES) {
        push_fifo2(0xBAD00001u);
        for (;;) wait_quantum();
    }

    uint32_t edge_words[EDGE_COUNT];
    for (uint32_t frame = 0u; frame < frames; ++frame) {
        // Xous sends one u32 FIFO word per 16-bit channel sample.
        const uint32_t left = pop_fifo1() & 0xFFFFu;
        const uint32_t right = pop_fifo1() & 0xFFFFu;
        write_gpio_pins(make_gpio_word(left, right, 0u));

        // Prepare all edge values outside the timing-critical output loop.
        // Each pair is BCLK-high for this bit, then BCLK-low with the next
        // bit's DIN/WS already established.
        for (uint32_t bit = 0u; bit < FRAME_BITS; ++bit) {
            const uint32_t current = make_gpio_word(left, right, bit);
            const uint32_t next_low = (bit + 1u < FRAME_BITS)
                ? make_gpio_word(left, right, bit + 1u)
                : 0u;
            edge_words[2u * bit] = current | BCLK_MASK;
            edge_words[2u * bit + 1u] = next_low;
        }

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
