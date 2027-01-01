/* SPDX-License-Identifier: Apache-2.0 */

/* КЛАНКЕР БОКС: two robots fight in a ring until their parts fly off. */

#include "game.h"

robot_t robots[2];
unsigned int frame;
unsigned char quit;
static unsigned int seed;

unsigned char rnd(void)
{
    seed ^= seed << 7;
    seed ^= seed >> 9;
    seed ^= seed << 8;
    return seed & 0xff;
}

/* Reads the keys that wait. A key of a player's move becomes that robot's
   wish, unless the computer plays it. Escape ends the fight. Returns the
   last key, or 0. */
unsigned char read_keys(void)
{
    unsigned char k, last = 0, p, m;
    while ((k = getkey()) != 0) {
        last = k;
        seed += k;
        if (k == 0x1b) {
            quit = 1;
            continue;
        }
        m = move_of_key(k, &p);
        if (m && !robots[p].ai) {
            robots[p].want = m;
            robots[p].want_t = 6;
        }
    }
    return last;
}

void main(void)
{
    unsigned char mode;
    seed = 0x5a17;
    timer_init();
    sound_init();
    /* The keyboard repeats soon and fast, without its click: 00h, A1h. */
    kb = 0;
    kbd_send();
    kb = 0xa1;
    kbd_send();
    for (;;) {
        quit = 0;
        mode = splash();
        if (!mode)
            break;
        seed += frame;
        builder(mode);
        if (!quit)
            fight();
    }
    sound_init();
    cls();
}
