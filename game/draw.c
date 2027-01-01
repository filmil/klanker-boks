/* SPDX-License-Identifier: Apache-2.0 */

/* Text, and the robots on the screen. */

#include "game.h"

const unsigned char *const choice_names[NCHOICE][8] = {
    {S_HEAD0, S_HEAD1, S_HEAD2, S_HEAD3},
    {S_HAND0, S_HAND1, S_HAND2, S_HAND3},
    {S_LEGS0, S_LEGS1, S_LEGS2},
    {S_TORSO0, S_TORSO1, S_TORSO2},
    {S_COLOR0, S_COLOR1},
    {S_NAME0, S_NAME1, S_NAME2, S_NAME3, S_NAME4, S_NAME5, S_NAME6, S_NAME7},
};
const unsigned char choice_count[NCHOICE] = {NHEAD, NHAND, NLEGS, NTORSO, NCOLOR, NNAME};
const unsigned char *const part_names[NCHOICE] = {S_PART0, S_PART1, S_PART2, S_PART3, S_PART4, S_PART5};

void cls(void)
{
    fx = 0;
    fy = 0;
    fw = COLUMNS;
    fh = 0; /* 256 rows */
    fv = 0;
    vfill();
}

void clear_rows(unsigned char row, unsigned char rows)
{
    fx = 0;
    fy = row;
    fw = COLUMNS;
    fh = rows;
    fv = 0;
    vfill();
}

void text(unsigned char col, unsigned char row, const unsigned char *s, unsigned char mask)
{
    while (*s) {
        gc = *s++;
        fx = col;
        fy = row;
        fv = mask;
        glyph();
        col += 2;
    }
}

unsigned char text_len(const unsigned char *s)
{
    unsigned char n = 0;
    while (*s++)
        n++;
    return n;
}

void text_center(unsigned char row, const unsigned char *s, unsigned char mask)
{
    text(64 - text_len(s), row, s, mask);
}

/* Letters 64 pixels wide and 40 rows high, with a dim shadow. */
void big_text(unsigned char col, unsigned char row, const unsigned char *s)
{
    unsigned char pass, r, i, bits;
    const unsigned char *g;
    const unsigned char *p;
    unsigned char c;
    for (pass = 0; pass < 2; pass++) {
        c = col + (pass ? 0 : 1);
        for (p = s; *p; p++) {
            g = font_bits + (unsigned int)(*p - 1) * 8;
            for (r = 0; r < 8; r++) {
                bits = g[r];
                for (i = 0; i < 8; i++) {
                    if (bits & 0x80) {
                        fx = c + i * 2;
                        fy = row + r * 5 + (pass ? 0 : 3);
                        fw = 2;
                        fh = 5;
                        fv = pass ? 0xff : 0x55;
                        vfill();
                    }
                    bits <<= 1;
                }
            }
            c += 16;
        }
    }
}

void number(unsigned char col, unsigned char row, unsigned char n, unsigned char mask)
{
    static unsigned char s[4];
    s[0] = S_DIGITS[n / 10];
    s[1] = S_DIGITS[n % 10];
    s[2] = 0;
    if (n < 10) {
        s[0] = s[1];
        s[1] = S_DIGITS[10]; /* a space */
    }
    text(col, row, s, mask);
}

static void part(const unsigned int *slots, unsigned char slot)
{
    pic = pictures + slots[slot];
    poly();
}

/* Draws a robot as it was last shown, or erases it. */
void robot_draw(robot_t *r, unsigned char erase)
{
    const unsigned int *slots = pose_part[r->d_pose];
    unsigned char front, back;
    if (erase) {
        front = back = 0;
    } else if (r->choice[4]) {
        front = PEN_GREY;
        back = PEN_DIM;
    } else {
        front = PEN_BRIGHT;
        back = PEN_GREY;
    }
    ox = r->d_x;
    oy = FLOOR - 64 - r->d_y;
    flip = r->d_face;
    pen = back;
    part(slots, SL_LEGB0 + r->choice[2]);
    part(slots, SL_FEETB);
    if (!(r->d_lost & LOST_BACK)) {
        part(slots, SL_ARMB);
        part(slots, SL_HANDB0 + r->choice[1]);
    }
    pen = front;
    part(slots, SL_TORSO0 + r->choice[3]);
    part(slots, SL_LEGF0 + r->choice[2]);
    part(slots, SL_FEETF);
    part(slots, SL_NECK);
    if (!(r->d_lost & LOST_HEAD)) {
        part(slots, SL_HEAD0 + r->choice[0]);
        if (!(r->d_lost & LOST_ORN))
            part(slots, SL_ORN0 + r->choice[0]);
    }
    if (!(r->d_lost & LOST_FRONT)) {
        part(slots, SL_ARMF);
        part(slots, SL_HANDF0 + r->choice[1]);
    }
}

/* Puts the robot on the screen as it is now. */
void robot_show(robot_t *r)
{
    r->d_pose = r->pose;
    r->d_face = r->face;
    r->d_lost = r->lost;
    r->d_x = r->x;
    r->d_y = r->y;
    r->shown = 1;
    robot_draw(r, 0);
}

void robot_hide(robot_t *r)
{
    if (r->shown)
        robot_draw(r, 1);
    r->shown = 0;
}

/* The parts of a robot in the order they are drawn, the back ones first:
   where each picture starts, or NONE for a lost part. */
#define NPART 12
#define NBACK 4
#define NONE 0xffff

static void parts_of(robot_t *r, unsigned char pose, unsigned char lost, unsigned int *out)
{
    const unsigned int *s = pose_part[pose];
    const unsigned char *c = r->choice;
    out[0] = s[SL_LEGB0 + c[2]];
    out[1] = s[SL_FEETB];
    out[2] = lost & LOST_BACK ? NONE : s[SL_ARMB];
    out[3] = lost & LOST_BACK ? NONE : s[SL_HANDB0 + c[1]];
    out[4] = s[SL_TORSO0 + c[3]];
    out[5] = s[SL_LEGF0 + c[2]];
    out[6] = s[SL_FEETF];
    out[7] = s[SL_NECK];
    out[8] = lost & LOST_HEAD ? NONE : s[SL_HEAD0 + c[0]];
    out[9] = lost & (LOST_HEAD | LOST_ORN) ? NONE : s[SL_ORN0 + c[0]];
    out[10] = lost & LOST_FRONT ? NONE : s[SL_ARMF];
    out[11] = lost & LOST_FRONT ? NONE : s[SL_HANDF0 + c[1]];
}

/* Moves a robot on the screen from how it was shown to how it is now, one
   part at a time: each part is erased and at once drawn anew, so that no
   part is gone for long. Parts that did not change stay. */
void robot_move(robot_t *r)
{
    static unsigned int old[NPART], now[NPART];
    unsigned char i, same, front, back;
    unsigned char old_x, old_y, new_x, new_y;
    if (!r->shown) {
        robot_show(r);
        return;
    }
    parts_of(r, r->d_pose, r->d_lost, old);
    parts_of(r, r->pose, r->lost, now);
    same = r->d_x == r->x && r->d_y == r->y && r->d_face == r->face;
    if (r->choice[4]) {
        front = PEN_GREY;
        back = PEN_DIM;
    } else {
        front = PEN_BRIGHT;
        back = PEN_GREY;
    }
    old_x = r->d_x;
    old_y = FLOOR - 64 - r->d_y;
    new_x = r->x;
    new_y = FLOOR - 64 - r->y;
    for (i = 0; i < NPART; i++) {
        if (same && old[i] == now[i])
            continue;
        if (old[i] != NONE) {
            ox = old_x;
            oy = old_y;
            flip = r->d_face;
            pen = 0;
            pic = pictures + old[i];
            poly();
        }
        if (now[i] != NONE) {
            ox = new_x;
            oy = new_y;
            flip = r->face;
            pen = i < NBACK ? back : front;
            pic = pictures + now[i];
            poly();
        }
    }
    r->d_pose = r->pose;
    r->d_face = r->face;
    r->d_lost = r->lost;
    r->d_x = r->x;
    r->d_y = r->y;
}
