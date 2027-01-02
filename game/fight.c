/* SPDX-License-Identifier: Apache-2.0 */

/* The fight: moves, hits, flying parts, the computer's robot, and rounds. */

#include "game.h"

#define X_MIN 24
#define X_MAX 232
/* The closest two robots come, in pairs. */
#define GAP 40
/* Half the width of a robot's body, where it can be hit. */
#define BODY 12
#define ROUND_SECONDS 60
#define ROW_WORD 40

typedef struct {
    unsigned char pose, ticks;
} step_t;

static const step_t punch_steps[] = {{P_WIND, 2}, {P_HIGH, 2}, {P_WIND, 1}, {0, 0}};
static const step_t kick_steps[] = {{P_CHAMBER, 2}, {P_KICK, 2}, {P_CHAMBER, 1}, {0, 0}};
static const step_t sweep_steps[] = {{P_SQUAT, 2}, {P_SWEEP, 3}, {P_SQUAT, 1}, {0, 0}};
static const step_t block_steps[] = {{P_BLOCK, 6}, {0, 0}};
static const step_t duck_steps[] = {{P_CROUCH, 1}, {P_DUCK, 5}, {P_CROUCH, 1}, {0, 0}};
static const step_t hurt_steps[] = {{P_HURT, 4}, {0, 0}};
static const step_t fallen_steps[] = {{P_FALLEN, 11}, {P_CROUCH, 2}, {0, 0}};

static const step_t *const state_steps[] = {
    0, 0, punch_steps, kick_steps, sweep_steps, block_steps, duck_steps,
    0, 0, hurt_steps, fallen_steps, 0, 0,
};

/* The flying parts. */
#define NPIECE 10
typedef struct {
    unsigned char kind, turn, spin, pen, resting, shown;
    int x, y;
    signed char vx, vy;
    unsigned char d_turn;
    int d_x, d_y;
    unsigned char bounces;
} piece_t;

piece_t pieces[NPIECE];
static unsigned char next_piece;
/* How high the middle of a piece lies on the floor, and how it lies. */
static const unsigned char piece_radius[NDEBRIS] = {15, 15, 15, 15, 10, 10, 10, 10, 6, 6, 6, 6, 4, 4};
static const unsigned char piece_rest[NDEBRIS] = {0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 0, 2};

static const unsigned char *const words[] = {S_HIT0, S_HIT1, S_HIT2, S_HIT3, S_HIT4};
static unsigned char word_ticks;
unsigned char seconds; /* the tests shorten a round with it */
static unsigned char second_ticks;
static unsigned char round_no;
static unsigned char round_over;

static unsigned char pen_of(robot_t *r)
{
    return r->choice[4] ? PEN_GREY : PEN_BRIGHT;
}

static int distance(void)
{
    int d = robots[0].x - robots[1].x;
    return d < 0 ? -d : d;
}

static void piece_draw(piece_t *p, unsigned char erase)
{
    if (p->d_y > FLOOR - 64)
        return; /* above the screen */
    pic = pictures + debris_part[p->kind][p->d_turn];
    ox = p->d_x;
    oy = FLOOR - 64 - p->d_y;
    flip = 0;
    pen = erase ? 0 : p->pen;
    poly();
}

/* A part flies off from (x, y). */
static void spawn(robot_t *r, unsigned char kind, int x, int y, signed char vx, signed char vy)
{
    piece_t *p = &pieces[next_piece];
    next_piece = (next_piece + 1) % NPIECE;
    if (p->shown) {
        piece_draw(p, 1);
        p->shown = 0;
    }
    p->kind = kind;
    p->x = x;
    p->y = y;
    p->vx = vx;
    p->vy = vy;
    p->turn = rnd() & 7;
    p->spin = (rnd() & 1) ? 1 : 7;
    p->pen = pen_of(r);
    p->resting = 0;
    p->bounces = 0;
}

static void pieces_move(void)
{
    unsigned char i;
    piece_t *p;
    for (i = 0; i < NPIECE; i++) {
        p = &pieces[i];
        if (p->resting || !p->pen)
            continue;
        p->x += p->vx;
        p->y += p->vy;
        p->vy -= 3;
        p->turn = (p->turn + p->spin) & 7;
        if (p->x < 8 || p->x > 247) {
            p->vx = -p->vx;
            p->x += p->vx * 2;
        }
        if (p->y <= piece_radius[p->kind]) {
            p->y = piece_radius[p->kind];
            /* A bounce keeps a third of the speed, and the third landing
               ends the flight. Without a count, gravity in whole rows can
               keep a piece hopping on the same spot for ever. */
            if (p->vy < -8 && p->bounces < 2) {
                p->bounces++;
                p->vy = -p->vy / 3;
                p->vx /= 2;
                sound_click();
            } else {
                p->resting = 1;
                p->turn = piece_rest[p->kind];
            }
        }
    }
}

/* The status line: names, health, time and wins. */
static void hud_health(unsigned char i)
{
    robot_t *r = &robots[i];
    unsigned char s;
    for (s = 0; s < FULL_HEALTH; s++) {
        fx = i == 0 ? 2 + s * 4 : 123 - s * 4;
        fy = 14;
        fw = 3;
        fh = 6;
        fv = s < r->health ? pen_of(r) : 0x11;
        vfill();
    }
}

static void hud_wins(void)
{
    unsigned char i, w;
    for (i = 0; i < 2; i++) {
        for (w = 0; w < 2; w++) {
            fx = i == 0 ? 2 + w * 4 : 123 - w * 4;
            fy = 24;
            fw = 3;
            fh = 4;
            fv = w < robots[i].wins ? 0xff : 0x11;
            vfill();
        }
    }
}

static void hud(void)
{
    const unsigned char *name;
    clear_rows(0, 38);
    name = choice_names[5][robots[0].choice[5]];
    text(2, 2, name, pen_of(&robots[0]));
    name = choice_names[5][robots[1].choice[5]];
    text(126 - 2 * text_len(name), 2, name, pen_of(&robots[1]));
    text(56, 2, S_ROUND, 0xff);
    number(68, 2, round_no, 0xff);
    hud_health(0);
    hud_health(1);
    hud_wins();
}

static void ring(void)
{
    /* The posts. */
    fx = 0;
    fy = 110;
    fw = 2;
    fh = FLOOR - 110;
    fv = 0xaa;
    vfill();
    fx = 126;
    vfill();
    /* The floor. */
    fx = 0;
    fy = FLOOR + 1;
    fw = COLUMNS;
    fh = 1;
    fv = 0xaa;
    vfill();
    fy = FLOOR + 4;
    fv = 0x11;
    vfill();
}

/* The ropes, set again where a robot erased bits of them. */
static void ropes(int x)
{
    int from = (x >> 1) - 32;
    int to = from + 64;
    if (from < 2)
        from = 2;
    if (to > COLUMNS - 2)
        to = COLUMNS - 2;
    fx = from;
    fw = to - from;
    fh = 1;
    fv = 0x55;
    fy = 120;
    vor();
    fy = 152;
    vor();
    fy = FLOOR + 1;
    fv = 0xaa;
    vor();
}

static void say(const unsigned char *w)
{
    clear_rows(ROW_WORD, 8);
    word_ticks = 10;
    text_center(ROW_WORD, w, 0xff);
}

static void begin(robot_t *r, unsigned char state)
{
    const step_t *s = state_steps[state];
    r->state = state;
    r->step = 0;
    r->t = 0;
    r->struck = 0;
    if (s)
        r->pose = s[0].pose;
}

static void lose(robot_t *r, unsigned char part)
{
    const pose_info_t *i = &pose_info[r->pose];
    int hx = r->x + (r->face ? -i->head_x : i->head_x);
    int hy = r->y + i->head_y;
    signed char back = r->face ? 3 : -3;
    if (r->lost & part)
        return;
    r->lost |= part;
    sound_boing();
    switch (part) {
    case LOST_ORN:
        spawn(r, 4 + r->choice[0], hx, hy + 20, back, 17);
        break;
    case LOST_BACK:
        spawn(r, 8 + r->choice[1], hx - back * 2, hy - 30, back * 2, 12);
        break;
    case LOST_FRONT:
        spawn(r, 8 + r->choice[1], hx, hy - 30, -back, 15);
        break;
    case LOST_HEAD:
        spawn(r, r->choice[0], hx, hy, back, 22);
        break;
    }
}

static void hurt(robot_t *a, robot_t *d, unsigned char damage, unsigned char knock)
{
    signed char push = a->face ? -8 : 8;
    d->health = d->health > damage ? d->health - damage : 0;
    hud_health(d == &robots[0] ? 0 : 1);
    sound_hit();
    say(words[rnd() % 5]);
    spawn(d, 12 + (rnd() & 1), d->x, d->y + 60, push / 2, 8 + (rnd() & 7));
    if (d->health <= 9)
        lose(d, LOST_ORN);
    if (d->health <= 6)
        lose(d, LOST_BACK);
    if (d->health <= 3)
        lose(d, LOST_FRONT);
    d->x += push;
    if (d->health == 0) {
        lose(d, LOST_HEAD);
        d->y = 0;
        d->state = ST_KO;
        d->pose = P_SLUMP;
        return;
    }
    if (d->y > 0) {
        d->vx = push / 4;
        d->vy = 0;
    }
    begin(d, knock ? ST_FALLEN : ST_HURT);
}

/* Checks whether the hand or foot of `a` lands on `d`. */
static void strike(robot_t *a, robot_t *d, unsigned char foot, unsigned char damage, unsigned char knock)
{
    const pose_info_t *i = &pose_info[a->pose];
    const pose_info_t *di = &pose_info[d->pose];
    int sx = a->x + (a->face ? -(foot ? i->foot_x : i->hand_x) : (foot ? i->foot_x : i->hand_x));
    int sy = a->y + (foot ? i->foot_y : i->hand_y);
    if (d->state == ST_FALLEN || d->state == ST_KO)
        return;
    if (sx < d->x - BODY || sx > d->x + BODY)
        return;
    if (sy < d->y + di->bottom - 2 || sy > d->y + di->top + 4)
        return;
    a->struck = 1;
    if (d->state == ST_BLOCK && sy > d->y + 24 && d->face != a->face) {
        sound_block();
        say(S_BLOCKED);
        d->x += a->face ? -4 : 4;
        return;
    }
    hurt(a, d, damage, knock);
}

static void face_other(robot_t *r, robot_t *o)
{
    r->face = r->x > o->x;
}

/* Starts the move that the player or the computer asked for. */
static void start_wish(robot_t *r)
{
    unsigned char m = r->want;
    signed char fwd = r->face ? -1 : 1;
    if (!m)
        return;
    if (r->state == ST_WALK && (m == M_FORWARD || m == M_BACK)) {
        r->vx = m == M_FORWARD ? 4 * fwd : -4 * fwd;
        r->step = 4;
        r->want = 0;
        return;
    }
    if (r->state != ST_IDLE && r->state != ST_WALK)
        return;
    r->want = 0;
    switch (m) {
    case M_FORWARD:
    case M_BACK:
        r->state = ST_WALK;
        r->vx = m == M_FORWARD ? 4 * fwd : -4 * fwd;
        r->step = 4;
        r->t = 0;
        break;
    case M_PUNCH:
        begin(r, ST_PUNCH);
        break;
    case M_KICK:
        begin(r, ST_KICK);
        break;
    case M_SWEEP:
        begin(r, ST_SWEEP);
        break;
    case M_BLOCK:
        begin(r, ST_BLOCK);
        break;
    case M_DUCK:
        begin(r, ST_DUCK);
        break;
    case M_JUMP:
    case M_FLYKICK:
        r->state = m == M_JUMP ? ST_JUMP : ST_FLYKICK;
        r->step = 0;
        r->t = 0;
        r->struck = 0;
        r->pose = P_CROUCH;
        break;
    }
}

/* One tick of a robot. */
static void robot_tick(robot_t *r, robot_t *o)
{
    const step_t *s;
    if (r->want_t && !--r->want_t)
        r->want = 0;
    start_wish(r);
    r->t++;
    switch (r->state) {
    case ST_IDLE:
        face_other(r, o);
        r->pose = (frame / 6) & 1 ? P_GUARD2 : P_GUARD;
        return;
    case ST_WALK:
        face_other(r, o);
        r->x += r->vx;
        r->pose = P_WALK1 + (r->t & 3);
        if (!--r->step)
            r->state = ST_IDLE;
        return;
    case ST_JUMP:
    case ST_FLYKICK:
        if (r->step == 0) {
            r->step = 1;
            r->vy = r->state == ST_JUMP ? 15 : 12;
            r->vx = r->state == ST_JUMP ? 0 : (r->face ? -6 : 6);
            r->pose = r->state == ST_JUMP ? P_TUCK : P_FLYKICK;
            sound_swish();
        } else if (r->step == 1) {
            r->x += r->vx;
            r->y += r->vy;
            r->vy -= 3;
            if (r->state == ST_FLYKICK && !r->struck)
                strike(r, o, 1, 2, 0);
            if (r->y <= 0) {
                r->y = 0;
                r->step = 2;
                r->t = 0;
                r->pose = P_CROUCH;
            }
        } else if (r->t >= 1) {
            r->state = ST_IDLE;
        }
        return;
    case ST_KO:
    case ST_CHEER:
        return;
    }
    if (r->state == ST_HURT && r->y > 0) {
        /* Hit in the air: it falls first. */
        r->x += r->vx;
        r->y += r->vy;
        r->vy -= 3;
        if (r->y < 0)
            r->y = 0;
    }
    s = state_steps[r->state] + r->step;
    if (r->t == 1 && r->step == 1) {
        if (r->state == ST_PUNCH || r->state == ST_KICK || r->state == ST_SWEEP)
            sound_swish();
    }
    if (r->step == 1 && !r->struck) {
        if (r->state == ST_PUNCH && !(r->lost & LOST_FRONT))
            strike(r, o, 0, 1, 0);
        else if (r->state == ST_KICK)
            strike(r, o, 1, 2, 0);
        else if (r->state == ST_SWEEP)
            strike(r, o, 1, 1, 1);
    }
    if (r->t >= s->ticks) {
        r->step++;
        r->t = 0;
        s++;
        if (!s->ticks) {
            r->state = ST_IDLE;
            r->y = 0;
            r->pose = P_GUARD;
            return;
        }
        r->pose = s->pose;
    }
}

/* The computer chooses a move for its robot. */
static void think(robot_t *r, robot_t *o)
{
    int d = distance();
    unsigned char c = rnd();
    unsigned char attack = o->step == 0 && (o->state == ST_PUNCH || o->state == ST_KICK || o->state == ST_SWEEP || o->state == ST_FLYKICK);
    if (r->think) {
        r->think--;
        return;
    }
    if (r->state != ST_IDLE && r->state != ST_WALK)
        return;
    r->want_t = 3;
    if (o->state == ST_FALLEN || o->state == ST_KO) {
        r->want = d > 40 ? M_FORWARD : M_NONE;
        r->think = 4;
        return;
    }
    if (attack && d < 64 && c < 120) {
        if (o->state == ST_SWEEP)
            r->want = M_JUMP;
        else if (o->state == ST_PUNCH && (c & 1))
            r->want = M_DUCK;
        else
            r->want = M_BLOCK;
        r->think = 2;
        return;
    }
    if (d > 56) {
        r->want = c < 210 ? M_FORWARD : M_FLYKICK;
        r->think = 1;
        return;
    }
    switch (c % 10) {
    case 0:
    case 1:
    case 2:
        r->want = (r->lost & LOST_FRONT) ? M_KICK : M_PUNCH;
        break;
    case 3:
    case 4:
    case 5:
        r->want = M_KICK;
        break;
    case 6:
    case 7:
        r->want = M_SWEEP;
        break;
    case 8:
        r->want = d > 44 ? M_FLYKICK : M_BACK;
        break;
    default:
        r->want = M_BACK;
        break;
    }
    r->think = 3 + (rnd() & 7);
}

/* Keeps the robots in the ring and apart. */
static void keep_apart(void)
{
    robot_t *a = &robots[0];
    robot_t *b = &robots[1];
    robot_t *l, *r;
    int mid;
    unsigned char i;
    for (i = 0; i < 2; i++) {
        if (robots[i].x < X_MIN)
            robots[i].x = X_MIN;
        if (robots[i].x > X_MAX)
            robots[i].x = X_MAX;
    }
    l = a->x <= b->x ? a : b;
    r = l == a ? b : a;
    if (r->x - l->x < GAP) {
        mid = (l->x + r->x) / 2;
        l->x = mid - GAP / 2;
        r->x = l->x + GAP;
        if (l->x < X_MIN) {
            l->x = X_MIN;
            r->x = X_MIN + GAP;
        }
        if (r->x > X_MAX) {
            r->x = X_MAX;
            l->x = X_MAX - GAP;
        }
    }
}

/* Erases everything that moves, then draws it where it is now. */
static unsigned char heal;

static unsigned char changed(robot_t *r)
{
    return !r->shown || r->d_pose != r->pose || r->d_face != r->face || r->d_lost != r->lost ||
           r->d_x != r->x || r->d_y != r->y;
}

static unsigned char piece_moved(piece_t *p)
{
    return !p->shown || p->d_turn != p->turn || p->d_x != p->x || p->d_y != p->y;
}

/* Erases what moved, then draws it where it is now. The robots take turns:
   one may be drawn again in even ticks and the other in odd ticks, which
   halves the work of a tick. A robot that stands still is drawn again when
   the other one moved close to it, whose erasing may have cut its lines.
   Pieces at rest are drawn again one a tick, to mend such cuts. */
static unsigned char dirty[2];

static void redraw(void)
{
    unsigned char i, turn = frame & 1;
    robot_t *r = &robots[turn];
    unsigned char moved = changed(r);
    unsigned char redraw_robot = moved || dirty[turn];
    piece_t *p;
    if (++heal == NPIECE)
        heal = 0;
    for (i = 0; i < NPIECE; i++) {
        p = &pieces[i];
        if (p->shown && piece_moved(p))
            piece_draw(p, 1);
    }
    if (redraw_robot) {
        int was = r->d_x;
        if (moved)
            robot_move(r);
        else
            robot_draw(r, 0); /* mend the cuts */
        ropes(was);
        if (r->x != was)
            ropes(r->x);
        dirty[turn] = 0;
        if (distance() < 72)
            dirty[1 - turn] = 1;
    }
    for (i = 0; i < NPIECE; i++) {
        p = &pieces[i];
        if (!p->pen || !(piece_moved(p) || i == heal))
            continue;
        p->d_turn = p->turn;
        p->d_x = p->x;
        p->d_y = p->y;
        p->shown = 1;
        piece_draw(p, 0);
    }
}

static void reset_robots(void)
{
    unsigned char i;
    robot_t *r;
    for (i = 0; i < 2; i++) {
        r = &robots[i];
        r->x = i ? 180 : 76;
        r->y = 0;
        r->vx = 0;
        r->vy = 0;
        r->face = i;
        r->state = ST_IDLE;
        r->pose = P_GUARD;
        r->health = FULL_HEALTH;
        r->lost = 0;
        r->want = 0;
        r->think = 10;
        r->shown = 0;
    }
    for (i = 0; i < NPIECE; i++) {
        pieces[i].pen = 0;
        pieces[i].shown = 0;
    }
}

static void wait_ticks(unsigned char n)
{
    while (n--) {
        tick_wait();
        frame++;
        sound_tick();
    }
}

/* One round. Returns the winner, 0 or 1, or 2 for a draw. */
static unsigned char play_round(void)
{
    unsigned char i, winner = 2, end_ticks = 0;
    reset_robots();
    cls();
    ring();
    hud();
    number(62, 14, ROUND_SECONDS, 0xff);
    robot_show(&robots[0]);
    robot_show(&robots[1]);
    say(S_FIGHT);
    sound_bell();
    seconds = ROUND_SECONDS;
    second_ticks = 0;
    round_over = 0;
    for (;;) {
        tick_wait();
        frame++;
        sound_tick();
        read_keys();
        if (quit)
            return 2;
        for (i = 0; i < 2; i++) {
            if (robots[i].ai && !round_over)
                think(&robots[i], &robots[1 - i]);
        }
        robot_tick(&robots[0], &robots[1]);
        robot_tick(&robots[1], &robots[0]);
        keep_apart();
        pieces_move();
        redraw();
        if (word_ticks && !--word_ticks)
            clear_rows(ROW_WORD, 8);
        if (round_over) {
            if (!--end_ticks)
                return winner;
            continue;
        }
        if (++second_ticks == TICKS_PER_SECOND) {
            second_ticks = 0;
            seconds--;
            number(62, 14, seconds, 0xff);
        }
        for (i = 0; i < 2; i++) {
            if (robots[i].state == ST_KO) {
                winner = 1 - i;
                round_over = 1;
                end_ticks = 35;
                robots[winner].want = 0;
                begin(&robots[winner], ST_IDLE);
                robots[winner].state = ST_CHEER;
                robots[winner].pose = P_CHEER;
                robots[winner].y = 0;
                say(S_KO);
                sound_bell();
            }
        }
        if (!round_over && seconds == 0) {
            round_over = 1;
            end_ticks = 35;
            if (robots[0].health != robots[1].health) {
                winner = robots[0].health > robots[1].health ? 0 : 1;
                robots[winner].state = ST_CHEER;
                robots[winner].pose = P_CHEER;
                robots[winner].y = 0;
                say(S_TIME);
            } else {
                say(S_DRAW);
            }
            sound_bell();
        }
    }
}

void fight(void)
{
    unsigned char w;
    robots[0].wins = 0;
    robots[1].wins = 0;
    for (round_no = 1; round_no <= 5; round_no++) {
        w = play_round();
        if (quit)
            return;
        if (w < 2)
            robots[w].wins++;
        if (robots[0].wins == 2 || robots[1].wins == 2)
            break;
    }
    cls();
    if (robots[0].wins == robots[1].wins) {
        text_center(100, S_DRAW, 0xff);
    } else {
        w = robots[0].wins > robots[1].wins ? 0 : 1;
        /* Above the head and the raised arms of every robot. */
        text_center(24, S_WINNER, 0xff);
        text_center(40, choice_names[5][robots[w].choice[5]], pen_of(&robots[w]));
        robots[w].x = 128;
        robots[w].y = 0;
        robots[w].face = 0;
        robots[w].pose = P_CHEER;
        robots[w].shown = 0;
        robot_show(&robots[w]);
    }
    text_center(244, S_PRESS, 0x55);
    while (getkey())
        ;
    for (w = 0; w < 170; w++) {
        wait_ticks(1);
        if (getkey())
            break;
    }
}

unsigned char arrow_as_keypad(unsigned char key)
{
    static const unsigned char keypad[] = "8264";
    if (key >= 0xc1 && key <= 0xc4)
        return keypad[key - 0xc1];
    return key;
}

unsigned char move_of_key(unsigned char key, unsigned char *player)
{
    static const unsigned char p1[] = "QWEASDZXC";
    static const unsigned char p2[] = "789456123";
    unsigned char i;
    key = arrow_as_keypad(key);
    if (key >= 'a' && key <= 'z')
        key -= 0x20;
    if (key >= 0xf1 && key <= 0xf9)
        key -= 0xc0; /* the keypad: F1h .. F9h */
    for (i = 0; i < 9; i++) {
        if (key == p1[i]) {
            *player = 0;
            return i + 1;
        }
        if (key == p2[i]) {
            *player = 1;
            return i + 1;
        }
    }
    return M_NONE;
}
