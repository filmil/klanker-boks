/* SPDX-License-Identifier: Apache-2.0 */

/* The title screen and the robot builder. */

#include "game.h"

static const unsigned char *const move_names[9] = {
    S_MOVE_Q, S_MOVE_W, S_MOVE_E, S_MOVE_A, S_MOVE_S, S_MOVE_D, S_MOVE_Z, S_MOVE_X, S_MOVE_C,
};
static const unsigned char keys1[] = "QWEASDZXC";
static const unsigned char keys2[] = "789456123";

/* A text of one character. */
static void letter(unsigned char col, unsigned char row, unsigned char code, unsigned char mask)
{
    static unsigned char s[2];
    s[0] = code;
    s[1] = 0;
    text(col, row, s, mask);
}

/* The codes of the key letters, from the texts. */
static unsigned char key_code(unsigned char c)
{
    switch (c) {
    case 'Q':
        return S_KEYS1[0];
    case 'W':
        return S_KEYS1[1];
    case 'E':
        return S_KEYS1[2];
    case 'A':
        return S_KEYS1[3];
    case 'S':
        return S_KEYS1[4];
    case 'D':
        return S_KEYS1[5];
    case 'Z':
        return S_KEYS1[6];
    case 'X':
        return S_KEYS1[7];
    case 'C':
        return S_KEYS1[8];
    }
    return S_DIGITS[c - '0'];
}

static const unsigned char demo_poses[] = {
    P_GUARD, P_GUARD2, P_GUARD, P_WIND, P_HIGH, P_WIND, P_GUARD, P_GUARD2,
    P_CHAMBER, P_KICK, P_CHAMBER, P_GUARD, P_BLOCK, P_BLOCK, P_GUARD2, P_GUARD,
};

static void demo_robots(void)
{
    unsigned char i;
    for (i = 0; i < 2; i++) {
        robots[i].x = i ? 218 : 38;
        robots[i].y = 0;
        robots[i].face = i;
        robots[i].lost = 0;
        robots[i].shown = 0;
        robots[i].pose = P_GUARD;
    }
}

/* The players, their keys and the modes. In the rows of the keys the robots
   of the title reach column 42 from the left and 85 from the right, so the
   keys stand between these. In the rows of the players and the modes they
   reach only 38 and 88. */
static void title_texts(void)
{
    unsigned char i;
    text(40, 98, S_PLAYER1, 0xff);
    text(74, 98, S_PLAYER2, 0xaa);
    for (i = 0; i < 9; i++) {
        letter(46, 110 + i * 10, key_code(keys1[i]), 0xff);
        text_center(110 + i * 10, move_names[i], 0x55);
        letter(80, 110 + i * 10, key_code(keys2[i]), 0xaa);
    }
    text_center(204, S_MENU1, 0xff);
    text_center(214, S_MENU2, 0xff);
    text_center(224, S_MENU3, 0xff);
    text_center(238, S_MENU_ESC, 0xaa);
    text_center(248, S_VERSION, 0x55);
}

/* Shows the title, the keys and the modes. Returns the mode, 1 to 3, or 0
   to leave the game. */
unsigned char splash(void)
{
    unsigned char i, k, t = 0;
    cls();
    big_text(8, 6, S_TITLE1);
    big_text(32, 50, S_TITLE2);
    title_texts();
    for (i = 0; i < NCHOICE; i++) {
        robots[0].choice[i] = 0;
        robots[1].choice[i] = 1;
    }
    demo_robots();
    robot_show(&robots[0]);
    robot_show(&robots[1]);
    for (;;) {
        tick_wait();
        frame++;
        sound_tick();
        k = getkey();
        if (k == 0x1b)
            return 0;
        if (k >= '1' && k <= '3')
            return k - '0';
        if (k >= 0xf1 && k <= 0xf3)
            return k - 0xf0;
        if (++t == 2)
            title_texts(); /* mend what was drawn over them */
        if (t == 4) {
            t = 0;
            for (i = 0; i < 2; i++) {
                robot_hide(&robots[i]);
                robots[i].pose = demo_poses[(frame / 4 + i * 8) & 15];
                robot_show(&robots[i]);
            }
        }
    }
}

/* The robot builder. */

#define ROW_PARTS 44
#define ROW_STEP 16

static unsigned char sel[2];
static unsigned char ready[2];
static unsigned char left[2];

static void show_choice(unsigned char p, unsigned char part)
{
    const unsigned char *name = choice_names[part][robots[p].choice[part]];
    unsigned char row = ROW_PARTS + part * ROW_STEP;
    unsigned char mark = sel[p] == part && !ready[p] ? 0xff : 0x55;
    static unsigned char arrow[2];
    arrow[1] = 0;
    /* Clear the player's side of the row. */
    fx = p ? 72 : 34;
    fy = row;
    fw = 22;
    fh = 8;
    fv = 0;
    vfill();
    if (p == 0) {
        text(56 - 2 * text_len(name), row, name, mark);
        arrow[0] = S_ARROWS[0];
        if (sel[p] == part && !ready[p])
            text(34, row, arrow, 0xff);
    } else {
        text(72, row, name, mark);
        arrow[0] = S_ARROWS[1];
        if (sel[p] == part && !ready[p])
            text(92, row, arrow, 0xff);
    }
}

static void show_side(unsigned char p)
{
    unsigned char col = p ? 112 : 16;
    const unsigned char *name = choice_names[5][robots[p].choice[5]];
    /* The name under the robot, and the time or the word ready. */
    fx = p ? 96 : 0;
    fy = 232;
    fw = 32;
    fh = 24;
    fv = 0;
    vfill();
    text(col - text_len(name), 234, name, 0xff);
    if (ready[p])
        text(col - text_len(S_READY), 246, S_READY, 0xff);
    else
        number(col - 2, 246, left[p], 0xaa);
}

static void set_ready(unsigned char p)
{
    unsigned char part;
    ready[p] = 1;
    sound_bell();
    for (part = 0; part < NCHOICE; part++)
        show_choice(p, part);
    show_side(p);
}

static void change(unsigned char p, unsigned char part, signed char by)
{
    robot_t *r = &robots[p];
    unsigned char n = choice_count[part];
    robot_hide(r);
    r->choice[part] = (r->choice[part] + n + by) % n;
    robot_show(r);
    show_choice(p, part);
    if (part == 5)
        show_side(p);
    sound_click();
}

static const unsigned char builder_keys[2][5] = {{'W', 'X', 'A', 'D', 'S'}, {'8', '2', '4', '6', '5'}};

static void builder_key(unsigned char k)
{
    unsigned char p, i, old;
    k = arrow_as_keypad(k);
    if (k >= 'a' && k <= 'z')
        k -= 0x20;
    if (k >= 0xf1 && k <= 0xf9)
        k -= 0xc0;
    for (p = 0; p < 2; p++) {
        if (robots[p].ai || ready[p])
            continue;
        for (i = 0; i < 5 && builder_keys[p][i] != k; i++)
            ;
        if (i == 5)
            continue;
        old = sel[p];
        if (i == 0)
            sel[p] = (sel[p] + NCHOICE - 1) % NCHOICE;
        else if (i == 1)
            sel[p] = (sel[p] + 1) % NCHOICE;
        else if (i == 2)
            change(p, sel[p], -1);
        else if (i == 3)
            change(p, sel[p], 1);
        else
            set_ready(p);
        if (old != sel[p]) {
            show_choice(p, old);
            show_choice(p, sel[p]);
            sound_click();
        }
        return;
    }
}

/* The players build their robots; each has a minute, and what is chosen
   when the minute is up is the robot. */
void builder(unsigned char mode)
{
    unsigned char p, i, t = 0, done = 0;
    robots[0].ai = mode == 3;
    robots[1].ai = mode != 2;
    cls();
    text_center(4, S_BUILD, 0xff);
    for (p = 0; p < 2; p++) {
        const unsigned char *label = robots[p].ai ? S_ROBOT : p ? S_PLAYER2 : S_PLAYER1;
        text(p ? 126 - 2 * text_len(label) : 2, 20, label, 0xff);
        sel[p] = 0;
        ready[p] = 0;
        left[p] = 60;
        if (robots[p].ai) {
            for (i = 0; i < NCHOICE; i++)
                robots[p].choice[i] = rnd() % choice_count[i];
        }
    }
    if (robots[0].ai && robots[0].choice[5] == robots[1].choice[5])
        robots[1].choice[5] = (robots[1].choice[5] + 1) % NNAME;
    for (i = 0; i < NCHOICE; i++)
        text(64 - text_len(part_names[i]), ROW_PARTS + i * ROW_STEP, part_names[i], 0x55);
    text_center(152, S_HELP_PART, 0x55);
    text_center(164, S_HELP_PICK, 0x55);
    text_center(176, S_HELP_READY, 0x55);
    robots[0].x = 32;
    robots[1].x = 224;
    for (p = 0; p < 2; p++) {
        robots[p].y = 0;
        robots[p].face = p;
        robots[p].lost = 0;
        robots[p].pose = P_GUARD;
        robots[p].shown = 0;
        robot_show(&robots[p]);
        for (i = 0; i < NCHOICE; i++)
            show_choice(p, i);
        if (robots[p].ai)
            ready[p] = 1;
        show_side(p);
    }
    for (;;) {
        tick_wait();
        frame++;
        sound_tick();
        while ((i = getkey()) != 0) {
            if (i == 0x1b) {
                quit = 1;
                return;
            }
            builder_key(i);
        }
        if (ready[0] && ready[1]) {
            if (++done == TICKS_PER_SECOND)
                return;
            continue;
        }
        if (++t == TICKS_PER_SECOND) {
            t = 0;
            for (p = 0; p < 2; p++) {
                if (ready[p])
                    continue;
                if (--left[p] == 0)
                    set_ready(p);
                else
                    show_side(p);
            }
        }
    }
}
