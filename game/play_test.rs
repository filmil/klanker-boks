// SPDX-License-Identifier: Apache-2.0

//! Plays the game on the harness: the title, the robot builder and its
//! minute, the moves, the hits and the fight of two computer robots.

use harness::{png, symbols, Runner};
use std::collections::HashMap;
use std::env;
use std::fs;

/// The size of a robot_t in game.h, and where its fields are.
const ROBOT: u16 = 33;
const CHOICE: u16 = 0;
const AI: u16 = 6;
const X: u16 = 7;
const Y: u16 = 9;
const STATE: u16 = 14;
const HEALTH: u16 = 18;
const LOST: u16 = 19;
const WINS: u16 = 24;

/// The states of game.h.
const ST_WALK: u8 = 1;
const ST_PUNCH: u8 = 2;
const ST_KICK: u8 = 3;
const ST_JUMP: u8 = 7;
const ST_KO: u8 = 11;

/// The places of the robots in the builder and at the start of a round.
const BUILDER_X: [u16; 2] = [32, 224];
const FIGHT_X: [u16; 2] = [76, 180];

struct Game {
    r: Runner,
    syms: HashMap<String, u16>,
}

impl Game {
    fn start() -> Game {
        let program = fs::read(env::var("GAME").unwrap()).unwrap();
        let syms = symbols(&fs::read_to_string(env::var("MAP").unwrap()).unwrap());
        let mut g = Game {
            r: Runner::new(&program),
            syms,
        };
        g.seconds(3);
        g
    }

    fn seconds(&mut self, s: u64) {
        self.r.frames(s * 50);
    }

    fn key(&mut self, k: u8) {
        self.r.keys.push_back(k);
        self.r.frames(10);
    }

    fn robot(&self, i: u16, field: u16) -> u8 {
        self.r.peek(self.syms["_robots"] + i * ROBOT + field)
    }

    /// Changes a byte of robot `i`.
    fn set(&mut self, i: u16, field: u16, value: u8) {
        self.poke("_robots", i * ROBOT + field, value);
    }

    fn poke(&mut self, name: &str, offset: u16, value: u8) {
        self.r.board.ram[usize::from(self.syms[name] + offset)] = value;
    }

    fn x(&self, i: u16) -> u16 {
        self.r.peek16(self.syms["_robots"] + i * ROBOT + X)
    }

    /// Both players press their key for ready.
    fn begin_fight(&mut self) {
        self.key(b'2');
        self.seconds(2);
        self.key(b'S');
        self.key(b'5');
        self.seconds(3);
        assert_eq!([self.x(0), self.x(1)], FIGHT_X, "the fight has begun");
    }

    /// Lit bytes of video memory in some rows.
    fn lit(&self, rows: std::ops::Range<usize>) -> usize {
        rows.flat_map(|row| (0..128).map(move |col| (col, row)))
            .filter(|&(col, row)| self.r.board.vram[col << 8 | row] != 0)
            .count()
    }
}

#[test]
fn the_title_shows_the_name_the_keys_and_the_modes() {
    let g = Game::start();
    assert!(g.lit(6..46) > 200, "the first word of the title");
    assert!(g.lit(50..90) > 100, "the second word of the title");
    assert!(g.lit(110..200) > 200, "the keys");
    assert!(g.lit(204..246) > 100, "the modes");
    assert!(g.lit(248..256) > 20, "the version");
}

/// The bytes of the title's texts: the second word of the name, the players,
/// the keys, the modes and the version.
fn title_texts(g: &Game) -> Vec<u8> {
    let word = (50..98).flat_map(|row| (32..96).map(move |col| (col, row)));
    let names = (98..106).flat_map(|row| (40..88).map(move |col| (col, row)));
    let keys = (106..200).flat_map(|row| (46..82).map(move |col| (col, row)));
    let modes = (204..256).flat_map(|row| (32..96).map(move |col| (col, row)));
    word.chain(names)
        .chain(keys)
        .chain(modes)
        .map(|(col, row)| g.r.board.vram[col << 8 | row])
        .collect()
}

#[test]
fn the_robots_of_the_title_keep_off_the_texts() {
    let mut g = Game::start();
    let first = title_texts(&g);
    // The robots take all their poses in less than 6 s. This is 48 s.
    for sample in 0..800 {
        g.r.frames(3);
        assert!(title_texts(&g) == first, "sample {sample}");
    }
}

#[test]
fn the_title_mends_its_texts() {
    let mut g = Game::start();
    let first = title_texts(&g);
    // A line that erases, and one that draws, through the letters of the
    // players, of the keys, of the modes and of the version.
    for value in [0, 0xff] {
        for row in [100, 113, 143, 173, 193, 207, 217, 227, 241, 251] {
            let before = title_texts(&g);
            for col in 46..82 {
                let byte = &mut g.r.board.vram[col << 8 | row];
                if *byte != 0 {
                    *byte = value;
                }
            }
            assert!(title_texts(&g) != before, "row {row} is damaged");
        }
        g.seconds(1);
        assert!(title_texts(&g) == first, "the texts are whole again");
    }
    if let Ok(dir) = env::var("TEST_UNDECLARED_OUTPUTS_DIR") {
        fs::write(format!("{dir}/title.png"), png(&g.r.picture())).unwrap();
    }
}

#[test]
fn the_tick_is_90_ms() {
    let mut g = Game::start();
    let before = g.r.peek16(g.syms["_frame"]);
    g.seconds(9);
    let ticks = g.r.peek16(g.syms["_frame"]) - before;
    assert!((95..=101).contains(&ticks), "{ticks} ticks in 9 s");
}

#[test]
fn the_builder_changes_a_part_and_keeps_the_choice() {
    let mut g = Game::start();
    g.key(b'2');
    g.seconds(2);
    assert_eq!([g.x(0), g.x(1)], BUILDER_X);
    assert_eq!(g.robot(0, CHOICE), 0);
    g.key(b'D');
    assert_eq!(g.robot(0, CHOICE), 1, "the next head");
    g.key(b'X');
    g.key(b'A');
    assert_eq!(g.robot(0, CHOICE + 1), 3, "the hands, one back");
    // The keypad codes F1h to F9h work as the digits do.
    let head = g.robot(1, CHOICE);
    g.key(0xf6);
    assert_eq!(g.robot(1, CHOICE), (head + 1) % 4);
}

#[test]
fn a_player_who_is_not_ready_gets_a_minute() {
    let mut g = Game::start();
    g.key(b'2');
    g.key(b'S'); // player 1 is ready, player 2 waits
    g.seconds(50);
    assert_eq!([g.x(0), g.x(1)], BUILDER_X, "still building at 50 s");
    g.seconds(14);
    assert_eq!([g.x(0), g.x(1)], FIGHT_X, "the fight after the minute");
}

#[test]
fn the_keys_move_the_robots() {
    let mut g = Game::start();
    g.begin_fight();
    g.key(b'D');
    assert_eq!(g.robot(0, STATE), ST_WALK);
    g.seconds(1);
    assert!(g.x(0) > FIGHT_X[0], "player 1 went forward");
    g.key(b'6');
    g.seconds(1);
    assert!(g.x(1) < FIGHT_X[1], "player 2 went forward");
    g.key(b'C');
    assert_eq!(g.robot(0, STATE), ST_KICK);
    g.seconds(1);
    g.key(0xf7);
    assert_eq!(g.robot(1, STATE), ST_PUNCH);
    g.seconds(1);
    g.key(b'W');
    assert_eq!(g.robot(0, STATE), ST_JUMP);
    g.r.frames(15);
    assert!(g.r.peek16(g.syms["_robots"] + Y) as i16 > 20, "in the air");
    g.seconds(2);
    assert_eq!(g.r.peek16(g.syms["_robots"] + Y), 0, "on the floor again");
}

#[test]
fn the_arrow_keys_work_as_the_keypad_of_player_2() {
    // The arrow keys send C1h up, C2h down, C3h right and C4h left, and
    // stand for the keypad 8, 2, 6 and 4.
    let mut g = Game::start();
    g.begin_fight();
    g.key(0xc3);
    g.seconds(1);
    assert!(g.x(1) < FIGHT_X[1], "right went as 6 does");
    let x = g.x(1);
    g.key(0xc4);
    g.seconds(1);
    assert!(g.x(1) > x, "left went as 4 does");
    g.key(0xc1);
    assert_eq!(g.robot(1, STATE), ST_JUMP, "up jumps as 8 does");
}

#[test]
fn a_kick_hurts_and_knocks_a_part_off() {
    let mut g = Game::start();
    g.begin_fight();
    for _ in 0..12 {
        g.key(b'D');
    }
    g.seconds(1);
    let mut hits = 0;
    for _ in 0..8 {
        g.key(b'C');
        g.seconds(1);
        hits += 1;
        if g.robot(1, HEALTH) <= 9 {
            break;
        }
    }
    assert!(g.robot(1, HEALTH) <= 9, "after {hits} kicks");
    assert_ne!(g.robot(1, LOST), 0, "a part flew off");
}

#[test]
fn the_sounds_reach_the_chip_and_not_the_screen() {
    // The ports of the sound chip. OUT (n),A would put a value from 80h up on
    // the address lines of the video memory, in the row with the same number.
    const AY_DATA: usize = 0xf4;
    const AY_SELECT: usize = 0xfc;
    let rows = |g: &Game| -> Vec<u8> {
        [AY_DATA, AY_SELECT]
            .iter()
            .flat_map(|row| (0..128).map(move |col| col << 8 | row))
            .map(|at| g.r.board.vram[at])
            .collect()
    };
    let mut g = Game::start();
    g.begin_fight();
    let before = rows(&g);
    for _ in 0..12 {
        g.key(b'D');
    }
    g.seconds(1);
    let (mut hit, mut boing) = (false, false);
    for _ in 0..8 {
        g.r.keys.push_back(b'C');
        for _ in 0..60 {
            g.r.frames(1);
            // The hit has the period 900, and the spring begins with 180 and
            // gets longer.
            hit |= g.r.board.ay[..2] == [0x84, 0x03];
            boing |= g.r.board.ay[4] >= 0x80;
        }
    }
    assert!(hit, "the pitch of the hit");
    assert!(boing, "the pitch of the spring");
    assert_eq!(rows(&g), before, "the sounds stay off the screen");
}

#[test]
fn two_computer_robots_fight_it_out() {
    let mut g = Game::start();
    g.key(b'3');
    g.seconds(3);
    assert_ne!([g.x(0), g.x(1)], BUILDER_X, "the fight has begun");
    let mut hurt = false;
    let mut knocked_out = false;
    for _ in 0..70 {
        g.seconds(1);
        hurt |= g.robot(0, HEALTH) < 12 || g.robot(1, HEALTH) < 12;
        knocked_out |= g.robot(0, STATE) == ST_KO || g.robot(1, STATE) == ST_KO;
        if knocked_out {
            break;
        }
    }
    assert!(hurt, "the robots hit each other");
    assert!(knocked_out, "one of them lost its head within 70 s");
}

/// Keeps the screen as a picture among the outputs of the test.
fn keep_picture(g: &Game, name: &str) {
    if let Ok(dir) = env::var("TEST_UNDECLARED_OUTPUTS_DIR") {
        fs::write(format!("{dir}/{name}.png"), png(&g.r.picture())).unwrap();
    }
}

/// Ends a match in the mode of this key, with this winner. It has this head, and
/// hands, legs and a torso of the number `body`.
fn end_of_match(mode: u8, winner: u16, head: u8, body: u8) -> Game {
    let mut g = Game::start();
    g.key(mode);
    if mode != b'3' {
        g.seconds(2);
        g.key(b'S');
        g.key(b'5');
    }
    g.seconds(3);
    let ai = [g.robot(0, AI) != 0, g.robot(1, AI) != 0];
    assert_eq!(ai, [mode == b'3', mode != b'2'], "the players");
    // One round is won, and the time of this one is almost over.
    g.set(winner, WINS, 1);
    g.set(1 - winner, WINS, 0);
    for (part, choice) in [head, body, body, body].into_iter().enumerate() {
        g.set(winner, CHOICE + part as u16, choice);
    }
    // Nothing is knocked off, because a robot without a head is lower.
    g.set(winner, LOST, 0);
    g.set(winner, HEALTH, 12);
    g.set(1 - winner, HEALTH, 2);
    g.poke("_seconds", 0, 1);
    for _ in 0..50 {
        g.r.frames(10);
        if g.robot(winner, WINS) == 2 {
            g.seconds(2);
            assert_eq!(g.robot(winner, LOST), 0, "the winner is whole");
            return g;
        }
    }
    panic!("the match did not end");
}

#[test]
fn the_name_of_the_winner_stands_clear_of_the_robot() {
    for mode in [b'1', b'2', b'3'] {
        for winner in [0, 1] {
            for robot in 0..16 {
                let (head, body) = (robot / 4, robot % 4);
                // Every robot in one mode, and some in the others.
                if mode != b'2' && head != body {
                    continue;
                }
                let g = end_of_match(mode, winner, head, body);
                let mode = mode as char;
                let what = format!("mode-{mode}-winner-{winner}-head-{head}-body-{body}");
                keep_picture(&g, &what);
                assert_eq!(g.x(winner), 128, "{what}");
                let top = (48..228).find(|&r| g.lit(r..r + 1) > 0);
                println!("{what}: the robot begins at row {top:?}");
                assert_eq!(g.lit(0..24) + g.lit(32..40), 0, "{what}: around it");
                assert!(g.lit(24..32) > 10, "{what}: the line above the name");
                assert!(g.lit(40..48) > 5, "{what}: the name");
                assert_eq!(g.lit(48..64), 0, "{what}: room under the name");
                assert!(g.lit(64..228) > 100, "{what}: the robot");
            }
        }
    }
}

#[test]
fn escape_leaves_the_game() {
    let mut g = Game::start();
    g.key(0x1b);
    g.seconds(1);
    assert!(g.r.ended);
}

/// The size of a piece_t in fight.c, and where its fields are.
const PIECE: u16 = 18;
const NPIECE: u16 = 10;
const P_PEN: u16 = 3;
const P_RESTING: u16 = 4;
const P_X: u16 = 6;
const P_Y: u16 = 8;

#[test]
fn flying_parts_come_to_rest_soon() {
    let mut g = Game::start();
    g.key(b'3');
    // When each piece began to fly, in samples of 40 ms, and where it was.
    // Between rounds the game does not move the pieces, so only a piece
    // that still moves counts as flying.
    let mut start = [None; NPIECE as usize];
    let mut at = [(0, 0); NPIECE as usize];
    let mut longest = 0;
    let mut seen = 0;
    for now in 0..(60 * 50 / 2) {
        g.r.frames(2);
        for i in 0..NPIECE {
            let p = g.syms["_pieces"] + i * PIECE;
            let flying = g.r.peek(p + P_PEN) != 0 && g.r.peek(p + P_RESTING) == 0;
            let here = (g.r.peek16(p + P_X), g.r.peek16(p + P_Y));
            let k = i as usize;
            match (flying, start[k]) {
                (false, _) => start[k] = None,
                (true, None) => {
                    start[k] = Some(now);
                    seen += 1;
                }
                (true, Some(from)) if here != at[k] => {
                    let t = now - from;
                    longest = longest.max(t);
                    assert!(
                        t < 100,
                        "piece {i} still moves after 4 s, at {},{}",
                        here.0,
                        here.1 as i16
                    );
                }
                _ => {}
            }
            at[k] = here;
        }
    }
    assert!(seen > 3, "only {seen} pieces flew");
    println!("the longest flight: {} ms", longest * 40);
}
