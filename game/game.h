/* SPDX-License-Identifier: Apache-2.0 */

/* КЛАНКЕР БОКС: the parts of the game and what they share. */

#ifndef GAME_H
#define GAME_H

#include "data.h"

/* video.s: drawing. The routines take their arguments in these. */
extern unsigned char lx0, ly0, lx1, ly1, pen;
extern const signed char *pic;
extern unsigned char ox, oy;
extern unsigned char flip;
extern unsigned char fx, fy, fw, fh, fv, gc;
void line(void);
void poly(void);
void vfill(void);
void vor(void);
void glyph(void);
unsigned char vget(void);

/* sys.s: the timer, the keyboard and the sound chip. */
extern unsigned char kb, ayr, ayv;
void timer_init(void);
void tick_wait(void);
unsigned char getkey(void);
void kbd_send(void);
void ay(void);

/* The screen: 128 columns of 4 pixels, 256 rows. */
#define COLUMNS 128
/* The row of the floor of the ring. */
#define FLOOR 228
/* A tick is 90 ms. */
#define TICKS_PER_SECOND 11

/* Pens: the levels of a line, a byte of four pixels at a time. */
#define PEN_BRIGHT 0xff
#define PEN_GREY 0xaa
#define PEN_DIM 0x55

/* The choices of the robot builder. */
#define NHEAD 4
#define NHAND 4
#define NLEGS 3
#define NTORSO 3
#define NCOLOR 2
#define NNAME 8
#define NCHOICE 6

/* What a robot does. */
enum {
    ST_IDLE,
    ST_WALK,
    ST_PUNCH,
    ST_KICK,
    ST_SWEEP,
    ST_BLOCK,
    ST_DUCK,
    ST_JUMP,
    ST_FLYKICK,
    ST_HURT,
    ST_FALLEN,
    ST_KO,
    ST_CHEER
};

/* The moves a player asks for, one key each. */
enum {
    M_NONE,
    M_PUNCH,
    M_JUMP,
    M_FLYKICK,
    M_BACK,
    M_BLOCK,
    M_FORWARD,
    M_SWEEP,
    M_DUCK,
    M_KICK
};

/* The parts a robot has lost. */
#define LOST_ORN 1
#define LOST_BACK 2
#define LOST_FRONT 4
#define LOST_HEAD 8

#define FULL_HEALTH 12

typedef struct {
    /* head, hand, legs, torso, color, name */
    unsigned char choice[NCHOICE];
    unsigned char ai;
    int x;           /* pairs of pixels from the left */
    int y;           /* rows above the floor */
    signed char vx;  /* pairs a tick */
    signed char vy;  /* rows a tick */
    unsigned char face; /* 1: facing left */
    unsigned char state;
    unsigned char t;    /* ticks in the state */
    unsigned char step; /* step of the move */
    unsigned char pose;
    unsigned char health;
    unsigned char lost;
    unsigned char struck; /* the attack of this move has landed or missed */
    unsigned char want;   /* the move asked for and not yet begun */
    unsigned char want_t; /* ticks the wish lasts */
    unsigned char think;  /* ticks until the computer decides again */
    unsigned char wins;
    /* What is on the screen, to erase it. */
    unsigned char shown;
    unsigned char d_pose, d_face, d_lost;
    int d_x, d_y;
} robot_t;

extern robot_t robots[2];
extern unsigned int frame;

/* main.c */
unsigned char rnd(void);
unsigned char read_keys(void);
extern unsigned char quit;

/* draw.c */
void cls(void);
void text(unsigned char col, unsigned char row, const unsigned char *s, unsigned char mask);
unsigned char text_len(const unsigned char *s);
void text_center(unsigned char row, const unsigned char *s, unsigned char mask);
void big_text(unsigned char col, unsigned char row, const unsigned char *s);
void number(unsigned char col, unsigned char row, unsigned char n, unsigned char mask);
void clear_rows(unsigned char row, unsigned char rows);
void robot_draw(robot_t *r, unsigned char erase);
void robot_show(robot_t *r);
void robot_hide(robot_t *r);
void robot_move(robot_t *r);
extern const unsigned char *const choice_names[NCHOICE][8];
extern const unsigned char choice_count[NCHOICE];
extern const unsigned char *const part_names[NCHOICE];

/* sound.c */
void sound_init(void);
void sound_tick(void);
void sound_hit(void);
void sound_block(void);
void sound_swish(void);
void sound_boing(void);
void sound_bell(void);
void sound_click(void);

/* menu.c */
unsigned char splash(void);
void builder(unsigned char mode);

/* fight.c */
void fight(void);
/* The arrow keys (C1h to C4h) as the keypad 8, 2, 6 and 4. */
unsigned char arrow_as_keypad(unsigned char key);
unsigned char move_of_key(unsigned char key, unsigned char *player);

#endif
