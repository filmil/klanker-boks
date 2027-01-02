// SPDX-License-Identifier: Apache-2.0

//! Writes the data of the game as C: the font, the texts, and the line
//! pictures of the robots in every pose.
//!
//! ```text
//! gen version.txt data.c data.h
//! gen --preview poses.pgm
//! ```
//!
//! A line picture is a list of points, two signed bytes each: x in pairs of
//! pixels forward of the robot's place, and y in rows above the floor, less
//! 64. A point with x = -128 lifts the pen before the next point, and
//! x = -127 ends the list.

mod font;
mod robot;

use robot::V;
use std::collections::HashMap;
use std::fmt::Write as _;

const PEN_UP: i8 = -128;
const END: i8 = -127;

/// The texts of the game, by the names the game knows them by.
const TEXTS: &[(&str, &str)] = &[
    ("TITLE1", "КЛАНКЕР"),
    ("TITLE2", "БОКС"),
    ("PLAYER1", "ИГРАЧ 1"),
    ("PLAYER2", "ИГРАЧ 2"),
    ("ROBOT", "РОБОТ"),
    ("MOVE_Q", "УДАРАЦ"),
    ("MOVE_W", "СКОК"),
    ("MOVE_E", "ЛЕТЕЋИ ШУТ"),
    ("MOVE_A", "НАЗАД"),
    ("MOVE_S", "БЛОК"),
    ("MOVE_D", "НАПРЕД"),
    ("MOVE_Z", "ЧИШЋЕЊЕ"),
    ("MOVE_X", "ЧУЧАЊ"),
    ("MOVE_C", "ШУТ"),
    ("MENU1", "1  ИГРАЧ ПРОТИВ РОБОТА"),
    ("MENU2", "2  ДВА ИГРАЧА"),
    ("MENU3", "3  РОБОТ ПРОТИВ РОБОТА"),
    ("MENU_ESC", "ESC  КРАЈ"),
    ("BUILD", "НАПРАВИ СВОГ РОБОТА"),
    ("PART0", "ГЛАВА"),
    ("PART1", "РУКЕ"),
    ("PART2", "НОГЕ"),
    ("PART3", "ТРУП"),
    ("PART4", "БОЈА"),
    ("PART5", "ИМЕ"),
    ("HEAD0", "КУТИЈА"),
    ("HEAD1", "КУПОЛА"),
    ("HEAD2", "ЛОНАЦ"),
    ("HEAD3", "ТЕЛЕВИЗОР"),
    ("HAND0", "КЛЕШТА"),
    ("HAND1", "ПЕСНИЦА"),
    ("HAND2", "ЧЕКИЋ"),
    ("HAND3", "ПУМПА"),
    ("LEGS0", "ОПРУГЕ"),
    ("LEGS1", "ЦЕВИ"),
    ("LEGS2", "КЛИПОВИ"),
    ("TORSO0", "БУРЕ"),
    ("TORSO1", "КАНТА"),
    ("TORSO2", "ОРМАН"),
    ("COLOR0", "СВЕТЛА"),
    ("COLOR1", "СИВА"),
    ("NAME0", "ЗВЕКАН"),
    ("NAME1", "ЛИМЕНКО"),
    ("NAME2", "ШРАФКО"),
    ("NAME3", "ЗУПЧАНИК"),
    ("NAME4", "КЛИПАН"),
    ("NAME5", "ТРАФО"),
    ("NAME6", "ДИОДА"),
    ("NAME7", "ЛЕМИЛИЦА"),
    ("HELP_PART", "ДЕО:  W X  /  8 2"),
    ("HELP_PICK", "ИЗБОР:  A D  /  4 6"),
    ("HELP_READY", "СПРЕМАН:  S  /  5"),
    ("READY", "СПРЕМАН!"),
    ("ROUND", "РУНДА"),
    ("FIGHT", "БОРБА!"),
    ("HIT0", "ДОЊК!"),
    ("HIT1", "КЛАНК!"),
    ("HIT2", "БАМ!"),
    ("HIT3", "ТРАС!"),
    ("HIT4", "БОИНГ!"),
    ("BLOCKED", "ЗВЕКТ!"),
    ("KO", "НОКАУТ!"),
    ("TIME", "ВРЕМЕ!"),
    ("DRAW", "НЕРЕШЕНО"),
    ("WINNER", "ПОБЕДНИК:"),
    ("PRESS", "ПРИТИСНИ ТАСТЕР"),
    ("DIGITS", "0123456789 "),
    ("KEYS1", "QWEASDZXC"),
    ("ARROWS", "><"),
];

/// What the title says about the version. Only a release has one.
fn version_text(version: &str) -> String {
    match version {
        "" => "ПРОБНА ВЕРЗИЈА".into(),
        v => format!("ВЕРЗИЈА {v}"),
    }
}

/// A line picture in the game's units.
fn encode(strokes: &[Vec<V>]) -> Vec<i8> {
    let mut out = vec![];
    for (i, stroke) in strokes.iter().enumerate() {
        if i > 0 {
            out.extend([PEN_UP, 0]);
        }
        for p in stroke {
            let x = (p.0 * 0.75).round().clamp(-126.0, 127.0) as i8;
            let y = (p.1.round() - 64.0).clamp(-128.0, 127.0) as i8;
            out.extend([x, y]);
        }
    }
    out.extend([END, 0]);
    out
}

/// The line pictures, each once, in one array.
#[derive(Default)]
struct Pictures {
    bytes: Vec<i8>,
    at: HashMap<Vec<i8>, usize>,
}

impl Pictures {
    fn add(&mut self, p: Vec<i8>) -> usize {
        if let Some(&i) = self.at.get(&p) {
            return i;
        }
        let i = self.bytes.len();
        self.bytes.extend(&p);
        self.at.insert(p, i);
        i
    }
}

fn pairs(x: f64) -> i32 {
    (x * 0.75).round() as i32
}

fn rows(y: f64) -> i32 {
    y.round().clamp(0.0, 255.0) as i32
}

fn bytes_list(out: &mut String, bytes: impl Iterator<Item = String>) {
    let all: Vec<String> = bytes.collect();
    for chunk in all.chunks(16) {
        writeln!(out, "    {},", chunk.join(", ")).unwrap();
    }
}

fn generate(version: &str) -> (String, String) {
    let mut h = String::new();
    let mut c = String::new();
    writeln!(h, "/* SPDX-License-Identifier: Apache-2.0 */").unwrap();
    writeln!(h, "/* Written by //gen. Do not edit. */\n").unwrap();
    writeln!(h, "#ifndef DATA_H\n#define DATA_H\n").unwrap();
    writeln!(c, "/* SPDX-License-Identifier: Apache-2.0 */").unwrap();
    writeln!(c, "/* Written by //gen. Do not edit. */\n").unwrap();
    writeln!(c, "#include \"data.h\"\n").unwrap();

    // The font.
    writeln!(h, "#define PEN_UP (-128)\n#define PIC_END (-127)\n").unwrap();
    writeln!(
        h,
        "/* 16 bytes of video memory for each glyph, from code 1. */"
    )
    .unwrap();
    writeln!(h, "extern const unsigned char font_video[];").unwrap();
    writeln!(
        h,
        "/* 8 rows of bits for each glyph, the leftmost pixel in bit 7. */"
    )
    .unwrap();
    writeln!(h, "extern const unsigned char font_bits[];\n").unwrap();
    writeln!(c, "const unsigned char font_video[] = {{").unwrap();
    bytes_list(
        &mut c,
        font::GLYPHS
            .iter()
            .flat_map(|(_, g)| font::video_rows(g))
            .map(|b| format!("0x{b:02x}")),
    );
    writeln!(c, "}};\n\nconst unsigned char font_bits[] = {{").unwrap();
    bytes_list(
        &mut c,
        font::GLYPHS
            .iter()
            .flat_map(|(_, g)| font::bit_rows(g))
            .map(|b| format!("0x{b:02x}")),
    );
    writeln!(c, "}};\n").unwrap();

    // The texts.
    let version = version_text(version);
    for (name, text) in TEXTS.iter().chain(&[("VERSION", version.as_str())]) {
        writeln!(h, "extern const unsigned char S_{name}[]; /* {text} */").unwrap();
        let codes: Vec<String> = text
            .chars()
            .map(font::code)
            .chain([0])
            .map(|b| b.to_string())
            .collect();
        writeln!(
            c,
            "const unsigned char S_{name}[] = {{{}}};",
            codes.join(", ")
        )
        .unwrap();
    }
    writeln!(h).unwrap();
    writeln!(c).unwrap();

    // The poses.
    let poses = robot::poses();
    writeln!(h, "enum {{").unwrap();
    for p in &poses {
        writeln!(h, "    P_{},", p.name).unwrap();
    }
    writeln!(h, "    NPOSE\n}};\n\nenum {{").unwrap();
    for s in robot::SLOTS {
        writeln!(h, "    SL_{s},").unwrap();
    }
    writeln!(h, "    NSLOT\n}};\n").unwrap();
    writeln!(
        h,
        "/* Where a pose reaches, in pairs forward of the robot and rows above the\n   floor. */"
    )
    .unwrap();
    writeln!(h, "typedef struct {{").unwrap();
    for f in [
        "signed char hand_x",
        "unsigned char hand_y",
        "signed char foot_x",
        "unsigned char foot_y",
        "unsigned char top",
        "unsigned char bottom",
        "signed char head_x",
        "unsigned char head_y",
        "signed char back_x",
        "signed char front_x",
    ] {
        writeln!(h, "    {f};").unwrap();
    }
    writeln!(h, "}} pose_info_t;\n").unwrap();
    writeln!(h, "extern const pose_info_t pose_info[NPOSE];").unwrap();
    writeln!(h, "extern const signed char pictures[];").unwrap();
    writeln!(
        h,
        "/* Where each slot of each pose starts in `pictures`. */"
    )
    .unwrap();
    writeln!(h, "extern const unsigned int pose_part[NPOSE][NSLOT];\n").unwrap();

    let mut pics = Pictures::default();
    let mut parts = vec![];
    let mut infos = vec![];
    for p in &poses {
        let j = p.joints();
        let slots = robot::slots(&j);
        parts.push(
            slots
                .iter()
                .map(|s| pics.add(encode(s)))
                .collect::<Vec<_>>(),
        );
        let head = j.head() + j.axis * (robot::HEAD / 2.0);
        let xs: Vec<f64> = slots.iter().flatten().flatten().map(|v| v.0).collect();
        let back = xs.iter().cloned().fold(f64::MAX, f64::min);
        let front = xs.iter().cloned().fold(f64::MIN, f64::max);
        infos.push([
            pairs(j.hand[0].0),
            rows(j.hand[0].1),
            pairs(j.foot[0].0),
            rows(j.foot[0].1),
            rows(j.top()),
            rows(j.bottom()),
            pairs(head.0),
            rows(head.1),
            pairs(back),
            pairs(front),
        ]);
    }
    let mut debris = vec![];
    for k in 0..robot::DEBRIS_KINDS {
        debris.push(
            (0..robot::TURNS)
                .map(|t| pics.add(encode(&robot::debris(k, t))))
                .collect::<Vec<_>>(),
        );
    }
    writeln!(c, "const pose_info_t pose_info[NPOSE] = {{").unwrap();
    for (p, i) in poses.iter().zip(&infos) {
        let s: Vec<String> = i.iter().map(|v| v.to_string()).collect();
        writeln!(c, "    {{{}}}, /* {} */", s.join(", "), p.name).unwrap();
    }
    writeln!(c, "}};\n\nconst unsigned int pose_part[NPOSE][NSLOT] = {{").unwrap();
    for part in &parts {
        let s: Vec<String> = part.iter().map(|v| v.to_string()).collect();
        writeln!(c, "    {{{}}},", s.join(", ")).unwrap();
    }
    writeln!(c, "}};\n").unwrap();
    writeln!(h, "#define NDEBRIS {}", robot::DEBRIS_KINDS).unwrap();
    writeln!(h, "#define NTURN {}", robot::TURNS).unwrap();
    writeln!(
        h,
        "extern const unsigned int debris_part[NDEBRIS][NTURN];\n"
    )
    .unwrap();
    writeln!(c, "const unsigned int debris_part[NDEBRIS][NTURN] = {{").unwrap();
    for d in &debris {
        let s: Vec<String> = d.iter().map(|v| v.to_string()).collect();
        writeln!(c, "    {{{}}},", s.join(", ")).unwrap();
    }
    writeln!(c, "}};\n\nconst signed char pictures[] = {{").unwrap();
    bytes_list(&mut c, pics.bytes.iter().map(|b| b.to_string()));
    writeln!(c, "}};").unwrap();
    writeln!(h, "#endif").unwrap();
    (c, h)
}

/// Draws every pose with the first parts, for looking at them.
fn preview() -> Vec<u8> {
    let poses = robot::poses();
    let (cw, ch) = (170usize, 200usize);
    let per_row = 6;
    let w = cw * per_row;
    let h = ch * poses.len().div_ceil(per_row);
    let mut img = vec![0u8; w * h];
    let mut plot = |x: i32, y: i32, v: u8| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            img[y as usize * w + x as usize] = v;
        }
    };
    for (n, p) in poses.iter().enumerate() {
        let ox = (n % per_row * cw + cw / 2) as f64;
        let oy = ((n / per_row + 1) * ch - 20) as f64;
        let slots = robot::slots(&p.joints());
        let pick = [0usize, 3, 7, 11, 15, 19, 20, 21, 24, 27, 28, 29];
        for &s in &pick {
            let level = if [15, 20, 24, 28].contains(&s) {
                150
            } else {
                255
            };
            for stroke in &slots[s] {
                for seg in stroke.windows(2) {
                    let (a, b) = (seg[0], seg[1]);
                    let steps = ((b - a).0.abs().max((b - a).1.abs()) * 2.0) as i32 + 1;
                    for i in 0..=steps {
                        let t = f64::from(i) / f64::from(steps);
                        let q = a + (b - a) * t;
                        // Pairs of pixels across, as on the screen.
                        let x = (ox + (q.0 * 0.75).round() * 2.0) as i32;
                        let y = (oy - q.1.round()) as i32;
                        plot(x, y, level);
                        plot(x + 1, y, level);
                    }
                }
            }
        }
        for x in 0..cw as i32 - 10 {
            plot(
                n as i32 % per_row as i32 * cw as i32 + x + 5,
                oy as i32 + 1,
                60,
            );
        }
    }
    let mut out = format!("P5 {w} {h} 255\n").into_bytes();
    out.extend(img);
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.as_slice() {
        [_, flag, out] if flag == "--preview" => std::fs::write(out, preview()).expect("write"),
        [_, version, c, h] => {
            let version = std::fs::read_to_string(version).expect("read the version");
            let (cs, hs) = generate(&version);
            std::fs::write(c, cs).expect("write the C file");
            std::fs::write(h, hs).expect("write the header");
        }
        _ => {
            eprintln!("usage: gen version.txt data.c data.h | gen --preview poses.pgm");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_is_in_the_font() {
        for (_, t) in TEXTS {
            for ch in t.chars() {
                font::code(ch);
            }
        }
    }

    #[test]
    fn the_version_is_in_the_data() {
        assert_eq!(version_text("1.20.3"), "ВЕРЗИЈА 1.20.3");
        for (version, text) in [("1.20.3", "ВЕРЗИЈА 1.20.3"), ("", "ПРОБНА ВЕРЗИЈА")]
        {
            let codes: Vec<String> = text.chars().map(|c| font::code(c).to_string()).collect();
            let want = format!("S_VERSION[] = {{{}, 0}};", codes.join(", "));
            assert!(generate(version).0.contains(&want));
        }
    }

    #[test]
    fn the_pictures_fit_their_bytes() {
        for p in robot::poses() {
            for s in robot::slots(&p.joints()) {
                for stroke in &s {
                    for v in stroke {
                        assert!((-60.0..190.0).contains(&v.1), "{} {v:?}", p.name);
                        assert!(v.0.abs() * 0.75 < 120.0, "{} {v:?}", p.name);
                    }
                }
            }
        }
    }

    #[test]
    fn a_picture_ends_and_lifts_the_pen() {
        let e = encode(&[vec![V(0.0, 64.0), V(4.0, 70.0)], vec![V(8.0, 0.0)]]);
        assert_eq!(e, vec![0, 0, 3, 6, PEN_UP, 0, 6, -64, END, 0]);
    }

    #[test]
    fn the_same_picture_is_kept_once() {
        let mut p = Pictures::default();
        let a = p.add(vec![1, 2, END, 0]);
        let b = p.add(vec![1, 2, END, 0]);
        assert_eq!(a, b);
        assert_eq!(p.bytes.len(), 4);
    }
}
