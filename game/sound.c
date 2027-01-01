/* SPDX-License-Identifier: Apache-2.0 */

/* Sounds on the AY sound card. Channel A makes the hits, channel B the
   bells and swishes, and channel C the springs that go boing. Each channel
   fades by itself, one step a tick. */

#include "game.h"

static unsigned char volume[3];
static unsigned char fade[3];
static unsigned int boing_period;
static unsigned char boing_up;

static void set(unsigned char reg, unsigned char value)
{
    ayr = reg;
    ayv = value;
    ay();
}

/* Tone on in the channels of `tones`, noise in those of `noises`. */
static unsigned char mixer = 0x3f;

static void mix(unsigned char channel, unsigned char tone, unsigned char noise)
{
    unsigned char bit = 1 << channel;
    mixer |= bit | (bit << 3);
    if (tone)
        mixer &= ~bit;
    if (noise)
        mixer &= ~(bit << 3);
    set(7, mixer);
}

static void start(unsigned char channel, unsigned char vol, unsigned char step)
{
    volume[channel] = vol;
    fade[channel] = step;
    set(8 + channel, vol);
}

static void tone(unsigned char channel, unsigned int period)
{
    set(channel * 2, period & 0xff);
    set(channel * 2 + 1, period >> 8);
}

void sound_init(void)
{
    unsigned char i;
    mixer = 0x3f;
    set(7, mixer);
    for (i = 0; i < 3; i++) {
        volume[i] = 0;
        set(8 + i, 0);
    }
}

void sound_tick(void)
{
    unsigned char i;
    for (i = 0; i < 3; i++) {
        if (!volume[i])
            continue;
        volume[i] = volume[i] > fade[i] ? volume[i] - fade[i] : 0;
        set(8 + i, volume[i]);
    }
    if (volume[2]) {
        /* The boing wobbles up and down as it falls. */
        boing_up ^= 1;
        boing_period += boing_up ? 40 : 90;
        tone(2, boing_period);
    }
}

void sound_hit(void)
{
    set(6, 20);
    tone(0, 900);
    mix(0, 1, 1);
    start(0, 15, 3);
}

void sound_block(void)
{
    tone(1, 60);
    mix(1, 1, 0);
    start(1, 13, 4);
}

void sound_swish(void)
{
    set(6, 4);
    mix(1, 0, 1);
    start(1, 8, 4);
}

void sound_boing(void)
{
    boing_period = 180;
    tone(2, boing_period);
    mix(2, 1, 0);
    start(2, 14, 1);
}

void sound_bell(void)
{
    tone(1, 110);
    mix(1, 1, 0);
    start(1, 15, 1);
}

void sound_click(void)
{
    tone(1, 40);
    mix(1, 1, 0);
    start(1, 10, 5);
}
