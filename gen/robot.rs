// SPDX-License-Identifier: Apache-2.0

//! The robots: their poses and the line pictures of their parts.
//!
//! A pose is a skeleton of joints, given by angles. The parts are drawn in
//! frames that follow the joints. Everything is worked out here, at build
//! time, so that the game only has to add the robot's place to each point.
//!
//! Here y goes up and x goes forward, both in rows of the screen. The game
//! gets x in pairs of pixels: a pair is as wide as 4/3 rows are high, so x
//! is multiplied by 3/4 on the way out.

/// A point or a vector.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V(pub f64, pub f64);

impl std::ops::Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        V(self.0 + o.0, self.1 + o.1)
    }
}
impl std::ops::Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        V(self.0 - o.0, self.1 - o.1)
    }
}
impl std::ops::Mul<f64> for V {
    type Output = V;
    fn mul(self, k: f64) -> V {
        V(self.0 * k, self.1 * k)
    }
}
impl V {
    fn len(self) -> f64 {
        self.0.hypot(self.1)
    }
    fn unit(self) -> V {
        self * (1.0 / self.len())
    }
    /// At a right angle: forward when the vector points up.
    fn perp(self) -> V {
        V(self.1, -self.0)
    }
}

/// The direction of a limb at an angle from straight down, in degrees;
/// positive angles turn it forward.
fn dir(deg: f64) -> V {
    let r = deg.to_radians();
    V(r.sin(), -r.cos())
}

pub const THIGH: f64 = 27.0;
pub const SHIN: f64 = 27.0;
pub const TORSO: f64 = 44.0;
pub const UPPER_ARM: f64 = 23.0;
pub const FOREARM: f64 = 23.0;
pub const NECK: f64 = 6.0;
pub const HEAD: f64 = 30.0;

/// A pose, as angles.
#[derive(Clone, Debug)]
pub struct Pose {
    pub name: &'static str,
    /// The hip forward of the middle of the robot.
    pub hip_x: f64,
    /// The height of the hip, when `fixed`; otherwise the feet stand on the
    /// ground.
    pub hip_y: f64,
    pub fixed: bool,
    /// The lean of the body from upright, forward positive.
    pub lean: f64,
    /// Thigh and knee of the front leg, then of the back leg.
    pub legs: [(f64, f64); 2],
    /// Upper arm and elbow of the front arm, then of the back arm.
    pub arms: [(f64, f64); 2],
}

/// The joints of a pose.
#[derive(Clone, Debug)]
pub struct Joints {
    pub hip: V,
    pub neck: V,
    pub axis: V,
    pub shoulder: V,
    pub knee: [V; 2],
    pub foot: [V; 2],
    pub elbow: [V; 2],
    pub hand: [V; 2],
}

impl Pose {
    pub fn joints(&self) -> Joints {
        let axis = V(self.lean.to_radians().sin(), self.lean.to_radians().cos());
        let mut j = Joints {
            hip: V(self.hip_x, self.hip_y),
            neck: V(0.0, 0.0),
            axis,
            shoulder: V(0.0, 0.0),
            knee: [V(0.0, 0.0); 2],
            foot: [V(0.0, 0.0); 2],
            elbow: [V(0.0, 0.0); 2],
            hand: [V(0.0, 0.0); 2],
        };
        j.neck = j.hip + axis * TORSO;
        j.shoulder = j.neck - axis * 6.0;
        for i in 0..2 {
            let (thigh, knee) = self.legs[i];
            j.knee[i] = j.hip + dir(thigh) * THIGH;
            j.foot[i] = j.knee[i] + dir(thigh + knee) * SHIN;
            let (upper, elbow) = self.arms[i];
            j.elbow[i] = j.shoulder + dir(upper) * UPPER_ARM;
            j.hand[i] = j.elbow[i] + dir(upper + elbow) * FOREARM;
        }
        if !self.fixed {
            let low = j.foot[0].1.min(j.foot[1].1);
            j.move_by(V(0.0, -low));
        }
        j
    }
}

impl Joints {
    fn move_by(&mut self, d: V) {
        self.hip = self.hip + d;
        self.neck = self.neck + d;
        self.shoulder = self.shoulder + d;
        for i in 0..2 {
            self.knee[i] = self.knee[i] + d;
            self.foot[i] = self.foot[i] + d;
            self.elbow[i] = self.elbow[i] + d;
            self.hand[i] = self.hand[i] + d;
        }
    }

    /// The bottom of the head.
    pub fn head(&self) -> V {
        self.neck + self.axis * NECK
    }

    /// The top of the robot, without its ornament.
    pub fn top(&self) -> f64 {
        let h = self.head() + self.axis * HEAD;
        [
            h.1,
            self.head().1,
            self.hand[0].1,
            self.hand[1].1,
            self.neck.1,
        ]
        .into_iter()
        .fold(f64::MIN, f64::max)
    }

    pub fn bottom(&self) -> f64 {
        [
            self.foot[0].1,
            self.foot[1].1,
            self.knee[0].1,
            self.knee[1].1,
            self.hip.1,
        ]
        .into_iter()
        .fold(f64::MAX, f64::min)
    }
}

const GUARD_ARMS: [(f64, f64); 2] = [(35.0, 95.0), (15.0, 110.0)];

/// Every pose of the game. The game names them P_<NAME>.
pub fn poses() -> Vec<Pose> {
    let p = |name, lean, legs, arms| Pose {
        name,
        hip_x: 0.0,
        hip_y: 0.0,
        fixed: false,
        lean,
        legs,
        arms,
    };
    let fixed = |name, hip_y, lean, legs, arms| Pose {
        name,
        hip_x: 0.0,
        hip_y,
        fixed: true,
        lean,
        legs,
        arms,
    };
    let mut high = p(
        "HIGH",
        10.0,
        [(25.0, -10.0), (-30.0, 0.0)],
        [(125.0, 0.0), (10.0, 110.0)],
    );
    high.hip_x = 4.0;
    vec![
        p("GUARD", 8.0, [(20.0, -20.0), (-18.0, -4.0)], GUARD_ARMS),
        p(
            "GUARD2",
            10.0,
            [(26.0, -30.0), (-20.0, -12.0)],
            [(38.0, 92.0), (18.0, 106.0)],
        ),
        p("WALK1", 8.0, [(30.0, -10.0), (-25.0, -5.0)], GUARD_ARMS),
        p("WALK2", 8.0, [(5.0, -30.0), (-5.0, -20.0)], GUARD_ARMS),
        p("WALK3", 8.0, [(-25.0, -5.0), (30.0, -10.0)], GUARD_ARMS),
        p("WALK4", 8.0, [(-5.0, -20.0), (5.0, -30.0)], GUARD_ARMS),
        p(
            "WIND",
            0.0,
            [(20.0, -20.0), (-18.0, -4.0)],
            [(-10.0, 130.0), (15.0, 110.0)],
        ),
        high,
        p("CHAMBER", -10.0, [(85.0, -95.0), (-5.0, -5.0)], GUARD_ARMS),
        p(
            "KICK",
            -22.0,
            [(100.0, 0.0), (-10.0, -5.0)],
            [(60.0, 80.0), (-20.0, 100.0)],
        ),
        p("SQUAT", 20.0, [(55.0, -110.0), (-30.0, -80.0)], GUARD_ARMS),
        p(
            "SWEEP",
            -5.0,
            [(70.0, 0.0), (-20.0, -70.0)],
            [(-30.0, 60.0), (40.0, 20.0)],
        ),
        p(
            "CROUCH",
            10.0,
            [(45.0, -90.0), (5.0, -85.0)],
            [(-30.0, 20.0), (-40.0, 20.0)],
        ),
        fixed(
            "TUCK",
            30.0,
            5.0,
            [(70.0, -110.0), (35.0, -110.0)],
            [(150.0, 10.0), (140.0, 20.0)],
        ),
        fixed(
            "FLYKICK",
            30.0,
            -25.0,
            [(88.0, 0.0), (25.0, -120.0)],
            [(120.0, 20.0), (60.0, 60.0)],
        ),
        p(
            "BLOCK",
            -5.0,
            [(24.0, -20.0), (-22.0, -4.0)],
            [(60.0, 115.0), (40.0, 125.0)],
        ),
        p(
            "DUCK",
            40.0,
            [(80.0, -120.0), (30.0, -120.0)],
            [(70.0, 90.0), (40.0, 110.0)],
        ),
        p(
            "HURT",
            -25.0,
            [(10.0, 0.0), (-30.0, -10.0)],
            [(150.0, 30.0), (170.0, 20.0)],
        ),
        {
            let mut f = fixed(
                "FALLEN",
                9.0,
                -90.0,
                [(80.0, 0.0), (70.0, 10.0)],
                [(-160.0, 0.0), (-175.0, 0.0)],
            );
            f.hip_x = 25.0;
            f
        },
        fixed(
            "SLUMP",
            14.0,
            30.0,
            [(85.0, 0.0), (80.0, 5.0)],
            [(10.0, 0.0), (5.0, 0.0)],
        ),
        p(
            "CHEER",
            0.0,
            [(20.0, -20.0), (-18.0, -4.0)],
            [(160.0, 20.0), (-160.0, -20.0)],
        ),
    ]
}

/// A part: lines in its own frame, u across and v along, both -64 .. 64
/// for the frame's size. Values past 64 reach outside the frame.
pub type Shape = Vec<Vec<(i32, i32)>>;

fn rect(u0: i32, v0: i32, u1: i32, v1: i32) -> Vec<(i32, i32)> {
    vec![(u0, v0), (u1, v0), (u1, v1), (u0, v1), (u0, v0)]
}

/// The bodies: barrel, can and cabinet.
pub fn torsos() -> Vec<Shape> {
    vec![
        vec![
            rect(-64, 0, 64, 64),
            vec![(-64, 54), (64, 54)],
            rect(-6, 24, 42, 42),
            vec![(18, 33), (32, 40)],
        ],
        vec![
            vec![(-48, 0), (48, 0), (64, 64), (-64, 64), (-48, 0)],
            vec![(-56, 34), (56, 34)],
            vec![(14, 44), (26, 52), (38, 44)],
            vec![(-30, 14), (-10, 24)],
        ],
        vec![
            rect(-60, 0, 60, 64),
            vec![(-60, 32), (60, 32)],
            vec![(14, 16), (26, 16)],
            vec![(14, 48), (26, 48)],
        ],
    ]
}

/// The heads: box, dome, pot and television.
pub fn heads() -> Vec<Shape> {
    let mut dome = vec![rect(-64, 0, 64, 28), rect(10, 8, 56, 20)];
    dome.push(
        (0..=6)
            .map(|i| {
                let a = f64::from(i) * std::f64::consts::PI / 6.0;
                ((64.0 * a.cos()) as i32, 28 + (36.0 * a.sin()) as i32)
            })
            .collect(),
    );
    vec![
        vec![
            rect(-64, 0, 64, 60),
            rect(6, 30, 26, 46),
            rect(36, 30, 56, 46),
            vec![(14, 14), (56, 14)],
        ],
        dome,
        vec![
            vec![(-56, 0), (56, 0), (64, 50), (-64, 50), (-56, 0)],
            vec![(-76, 50), (76, 50)],
            vec![(-62, 36), (-80, 36), (-80, 26), (-60, 26)],
            vec![(62, 36), (80, 36), (80, 26), (60, 26)],
            vec![(12, 26), (26, 26)],
            vec![(38, 26), (52, 26)],
        ],
        vec![
            rect(-64, 0, 64, 52),
            rect(-36, 8, 52, 44),
            vec![(-28, 26), (-10, 36), (8, 18), (28, 34), (44, 26)],
            vec![(-56, 20), (-46, 20)],
        ],
    ]
}

/// The ornaments on top of the heads, which fly off first.
pub fn ornaments() -> Vec<Shape> {
    vec![
        vec![
            vec![(0, 60), (0, 84)],
            vec![(-10, 86), (0, 96), (10, 86), (0, 78), (-10, 86)],
        ],
        vec![
            rect(-10, 64, 10, 76),
            vec![(0, 82), (0, 92)],
            vec![(-16, 80), (-26, 88)],
            vec![(16, 80), (26, 88)],
        ],
        vec![
            vec![(-52, 50), (-40, 60), (40, 60), (52, 50)],
            rect(-8, 60, 8, 70),
        ],
        vec![
            vec![(-34, 104), (0, 52), (34, 104)],
            rect(-40, 104, -28, 110),
            rect(28, 104, 40, 110),
        ],
    ]
}

/// The hands: claw, fist, hammer and plunger. v runs along the forearm.
pub fn hands() -> Vec<Shape> {
    vec![
        vec![
            vec![(-64, 0), (64, 0)],
            vec![(-64, 0), (-64, 40), (-20, 64)],
            vec![(64, 0), (64, 40), (20, 64)],
        ],
        vec![rect(-64, 0, 64, 64)],
        vec![vec![(0, 0), (0, 40)], rect(-110, 40, 110, 80)],
        vec![
            vec![(0, 0), (0, 30)],
            vec![(-84, 64), (-60, 30), (60, 30), (84, 64), (-84, 64)],
        ],
    ]
}

/// Maps a shape into a frame.
fn place(shape: &Shape, origin: V, a: V, p: V) -> Vec<Vec<V>> {
    shape
        .iter()
        .map(|stroke| {
            stroke
                .iter()
                .map(|&(u, v)| origin + p * (f64::from(u) / 64.0) + a * (f64::from(v) / 64.0))
                .collect()
        })
        .collect()
}

/// A spring from `a` to `b`, with `teeth` bends.
fn spring(a: V, b: V, teeth: usize, width: f64) -> Vec<V> {
    let d = b - a;
    let side = d.unit().perp() * width;
    let mut out = vec![a];
    for i in 1..teeth {
        let s = if i % 2 == 1 { 1.0 } else { -1.0 };
        out.push(a + d * (i as f64 / teeth as f64) + side * s);
    }
    out.push(b);
    out
}

/// The kinds of legs: springs, pipes and pistons.
pub const LEG_KINDS: usize = 3;

fn leg(kind: usize, hip: V, knee: V, foot: V) -> Vec<Vec<V>> {
    let mut out = vec![];
    for (a, b) in [(hip, knee), (knee, foot)] {
        let side = (b - a).unit().perp();
        match kind {
            0 => out.push(spring(a, b, 5, 4.0)),
            1 => {
                out.push(vec![a + side * 3.0, b + side * 3.0]);
                out.push(vec![a - side * 3.0, b - side * 3.0]);
            }
            _ => {
                let m = a + (b - a) * 0.45;
                out.push(vec![a, m]);
                out.push(vec![
                    m + side * 4.0,
                    b + side * 4.0,
                    b - side * 4.0,
                    m - side * 4.0,
                    m + side * 4.0,
                ]);
            }
        }
    }
    if kind != 0 {
        let s = 2.5;
        out.push(vec![
            knee + V(-s, -s),
            knee + V(s, -s),
            knee + V(s, s),
            knee + V(-s, s),
            knee + V(-s, -s),
        ]);
    }
    out
}

/// The slots of a pose: each is one list of lines that the game draws or
/// leaves out as a whole.
pub const SLOTS: &[&str] = &[
    "TORSO0", "TORSO1", "TORSO2", "HEAD0", "HEAD1", "HEAD2", "HEAD3", "ORN0", "ORN1", "ORN2",
    "ORN3", "HANDF0", "HANDF1", "HANDF2", "HANDF3", "HANDB0", "HANDB1", "HANDB2", "HANDB3", "ARMF",
    "ARMB", "LEGF0", "LEGF1", "LEGF2", "LEGB0", "LEGB1", "LEGB2", "FEETF", "FEETB", "NECK",
];

/// The lines of every slot of a pose, in rows.
pub fn slots(j: &Joints) -> Vec<Vec<Vec<V>>> {
    let axis = j.axis;
    let perp = axis.perp();
    let mut out = vec![];
    for t in torsos() {
        out.push(place(&t, j.hip, j.neck - j.hip, perp * 16.0));
    }
    let head = j.head();
    for h in heads() {
        out.push(place(&h, head, axis * HEAD, perp * 13.0));
    }
    for o in ornaments() {
        out.push(place(&o, head, axis * HEAD, perp * 13.0));
    }
    for i in 0..2 {
        let along = (j.hand[i] - j.elbow[i]).unit();
        for h in hands() {
            out.push(place(&h, j.hand[i], along * 8.0, along.perp() * 5.0));
        }
    }
    for i in 0..2 {
        out.push(vec![vec![j.shoulder, j.elbow[i], j.hand[i]]]);
    }
    for i in 0..2 {
        for k in 0..LEG_KINDS {
            out.push(leg(k, j.hip, j.knee[i], j.foot[i]));
        }
    }
    for i in 0..2 {
        // A flat foot with a heel, under the ankle.
        out.push(vec![[(-64, 64), (-64, 0), (64, 0)]
            .iter()
            .map(|&(u, v)| j.foot[i] + V(10.0 * f64::from(u) / 64.0, 5.0 * f64::from(v) / 64.0))
            .collect()]);
    }
    out.push(vec![spring(j.neck, head, 3, 3.0)]);
    assert_eq!(out.len(), SLOTS.len());
    out
}

/// The kinds of pieces that fly off: a head with its ornament for each head,
/// the ornaments, an arm with each hand, a bolt and a spring.
pub const DEBRIS_KINDS: usize = 14;
/// The turns of a flying piece: eighths of a circle.
pub const TURNS: usize = 8;

/// A flying piece at a turn, around its middle.
pub fn debris(kind: usize, turn: usize) -> Vec<Vec<V>> {
    let angle = (turn as f64) * std::f64::consts::PI / 4.0;
    let up = V(-angle.sin(), angle.cos());
    let side = up.perp();
    match kind {
        0..=3 => {
            let origin = up * (-HEAD / 2.0);
            let mut s = place(&heads()[kind], origin, up * HEAD, side * 13.0);
            s.extend(place(&ornaments()[kind], origin, up * HEAD, side * 13.0));
            s
        }
        4..=7 => {
            let origin = up * (-HEAD * 1.2);
            place(&ornaments()[kind - 4], origin, up * HEAD, side * 13.0)
        }
        8..=11 => {
            let a = up * (-22.0);
            let b = up * 18.0;
            let mut s = vec![vec![a, b]];
            s.extend(place(&hands()[kind - 8], b, up * 8.0, side * 5.0));
            s
        }
        12 => {
            let pts = (0..=6)
                .map(|i| {
                    let t = angle + f64::from(i) * std::f64::consts::PI / 3.0;
                    V(4.0 * t.cos(), 4.0 * t.sin())
                })
                .collect();
            vec![pts, vec![up * 4.0, up * (-4.0)]]
        }
        _ => vec![spring(up * (-10.0), up * 10.0, 6, 4.0)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(name: &str) -> Joints {
        poses()
            .into_iter()
            .find(|p| p.name == name)
            .unwrap()
            .joints()
    }

    #[test]
    fn standing_poses_stand_on_the_ground() {
        for p in poses().iter().filter(|p| !p.fixed) {
            let j = p.joints();
            let low = j.foot[0].1.min(j.foot[1].1);
            assert!(low.abs() < 1e-9, "{}", p.name);
        }
    }

    #[test]
    fn a_duck_is_under_a_high_punch() {
        let punch = pose("HIGH").hand[0].1;
        assert!(
            pose("DUCK").top() + 4.0 < punch,
            "{} {}",
            pose("DUCK").top(),
            punch
        );
        assert!(pose("GUARD").top() > punch + 4.0);
    }

    #[test]
    fn a_sweep_is_low_and_a_kick_is_in_the_middle() {
        assert!(pose("SWEEP").foot[0].1 < 14.0);
        let kick = pose("KICK").foot[0].1;
        let guard = pose("GUARD");
        assert!(kick > guard.hip.1 && kick < guard.neck.1, "{kick}");
    }

    #[test]
    fn the_limbs_keep_their_length() {
        for p in poses() {
            let j = p.joints();
            for i in 0..2 {
                assert!(((j.knee[i] - j.hip).len() - THIGH).abs() < 1e-9);
                assert!(((j.hand[i] - j.elbow[i]).len() - FOREARM).abs() < 1e-9);
            }
        }
    }
}
