// SPDX-License-Identifier: Apache-2.0

//! Starts the TIM-011 from the game's diskette, with the boot ROM, keyboard
//! ROM and system, and checks that the game comes up by itself: its title
//! must be on the screen as the game draws it when it runs alone in the
//! harness. Then it checks that the keypad of player 2 works in the robot
//! builder, as the keypad codes pass through the system.

use std::env;
use std::fs;
use tim011::disk::Disk;
use tim011::machine::{Machine, FRAME_CYCLES};
use tim011::CLOCK_HZ;

/// The rows of the title, above the heads of the robots beside it.
const TITLE_ROWS: std::ops::Range<usize> = 6..70;
/// Bytes in a row of video memory: one for each 4 pixels.
const COLUMNS: usize = 128;
/// Seconds from power on until the game runs, with some to spare.
const START_SECONDS: u32 = 40;
/// The keypad key 6: row 11, bit 2 of the keyboard matrix.
const KEYPAD_6: (usize, u8) = (11, 2);

fn read(var: &str) -> Vec<u8> {
    let path = env::var(var).unwrap_or_else(|_| panic!("{var} is not set"));
    fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Video memory laid out as the game addresses it: column * 256 + row.
fn block(vram: &[u8], rows: std::ops::Range<usize>, cols: std::ops::Range<usize>) -> Vec<u8> {
    rows.flat_map(|row| cols.clone().map(move |col| vram[col << 8 | row]))
        .collect()
}

#[test]
fn the_diskette_starts_the_game() {
    let mut alone = harness::Runner::new(&read("GAME"));
    alone.frames(150);
    let title = block(&alone.board.vram, TITLE_ROWS, 0..COLUMNS);
    assert!(title.iter().any(|&b| b != 0), "the harness drew no title");

    let mut m = Machine::new(&read("BOOT_ROM"), &read("KEYBOARD_ROM"), 48_000).unwrap();
    m.insert(0, Some(Disk::from_image(read("DISK"), true).unwrap()));
    run(&mut m, START_SECONDS);
    let got = block(m.video_memory().0, TITLE_ROWS, 0..COLUMNS);
    let differ = title.iter().zip(&got).filter(|(a, b)| a != b).count();
    assert_eq!(differ, 0, "{differ} bytes of the title differ");

    // Two players; player 2 picks the next head on the keypad.
    m.type_text("2");
    run(&mut m, 3);
    let head = |m: &Machine| block(m.video_memory().0, 44..52, 72..96);
    let before = head(&m);
    m.keyboard().set_key(KEYPAD_6.0, KEYPAD_6.1, true);
    run(&mut m, 1);
    m.keyboard().set_key(KEYPAD_6.0, KEYPAD_6.1, false);
    run(&mut m, 1);
    assert_ne!(before, head(&m), "the keypad changed the head of robot 2");
}

fn run(m: &mut Machine, seconds: u32) {
    let mut left = u64::from(seconds) * u64::from(CLOCK_HZ);
    while left > 0 {
        let n = left.min(u64::from(FRAME_CYCLES)) as u32;
        m.run(n);
        m.take_samples();
        left -= u64::from(n);
    }
}
