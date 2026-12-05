//! The wildlife of the open world: animals that bring the land to life without being
//! creatures of the game (they cannot be met): flocks of birds, rabbits, deer, foxes,
//! ducks, fish, frogs, dragonflies and bees. Where each one lives is decided once, the same
//! every time; where it is at a given moment is a pure function of the time and of where
//! the player stands (rabbits, deer and foxes keep their distance).

use koru_core::PlaceId;
use koru_core::world::{REGIONS, region};

use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, mix};
use crate::model::{Model, Part};
use crate::open::{ground_height, metres, path_distance, stream_at};
use crate::world::Noise;

/// The kinds of animals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Bird,
    Rabbit,
    Deer,
    Fox,
    Duck,
    Fish,
    Frog,
    Dragonfly,
    Bee,
}

impl Kind {
    pub const ALL: [Kind; 9] = [
        Kind::Bird,
        Kind::Rabbit,
        Kind::Deer,
        Kind::Fox,
        Kind::Duck,
        Kind::Fish,
        Kind::Frog,
        Kind::Dragonfly,
        Kind::Bee,
    ];

    /// How big it is drawn: larger than life, so that it reads on a phone screen.
    pub fn size(self) -> f32 {
        match self {
            Kind::Bird => 2.2,
            Kind::Rabbit => 1.7,
            Kind::Deer => 1.25,
            Kind::Fox => 1.5,
            Kind::Duck => 1.6,
            Kind::Fish => 1.6,
            Kind::Frog => 2.0,
            Kind::Dragonfly => 2.5,
            Kind::Bee => 3.0,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Kind::Bird => "bird",
            Kind::Rabbit => "rabbit",
            Kind::Deer => "deer",
            Kind::Fox => "fox",
            Kind::Duck => "duck",
            Kind::Fish => "fish",
            Kind::Frog => "frog",
            Kind::Dragonfly => "dragonfly",
            Kind::Bee => "bee",
        }
    }
}

/// One animal: what it is, where it lives, how far it roams, and its own rhythm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Critter {
    pub kind: Kind,
    pub home: [f32; 2],
    pub range: f32,
    /// 0 to 1: shifts its moves in time, so that no two animals move together.
    pub phase: f32,
    /// For birds: how high the flock flies; for water animals: the height of the water.
    pub height: f32,
}

/// Where an animal is, which way it faces (degrees around Y, 0 faces −Z like every
/// model) and how it leans (degrees around X: a jumping fish, a diving bird).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: V3,
    pub yaw: f32,
    pub tilt: f32,
    /// Out of sight (a fish under the water).
    pub hidden: bool,
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The heart of a region, in metres.
fn heart(place: PlaceId) -> [f32; 2] {
    metres(region(place).center)
}

/// The middle of the lake's water: the pond of the valley.
fn lake() -> [f32; 2] {
    koru_core::world::POND.0
}

/// A point around `centre`, between `near` and `far` metres, away from the paths and the
/// stream.
fn around(noise: &mut Noise, centre: [f32; 2], near: f32, far: f32) -> [f32; 2] {
    for _ in 0..40 {
        let a = noise.range(0.0, std::f32::consts::TAU);
        let r = noise.range(near, far);
        let p = [centre[0] + a.cos() * r, centre[1] + a.sin() * r];
        if path_distance(p[0], p[1]) > 3.0 && stream_at(p[0], p[1]).0 > 4.0 {
            return p;
        }
    }
    [centre[0] + near, centre[1]]
}

/// Every animal of the world.
pub fn critters() -> Vec<Critter> {
    let mut noise = Noise(8128);
    let mut out = Vec::new();
    let mut add = |kind, home, range, phase, height| {
        out.push(Critter {
            kind,
            home,
            range,
            phase,
            height,
        })
    };
    let green = [
        PlaceId::Camp,
        PlaceId::Meadow,
        PlaceId::River,
        PlaceId::Grove,
    ];
    // In sight from the camp: two rabbits, a deer and a fox ahead.
    let camp = heart(PlaceId::Camp);
    for (dx, dz, kind, range) in [
        (-3.5, 5.0, Kind::Rabbit, 1.0),
        (3.8, 7.0, Kind::Rabbit, 1.2),
        (6.5, 12.0, Kind::Deer, 2.0),
        (-6.5, 11.0, Kind::Fox, 2.5),
    ] {
        add(kind, [camp[0] + dx, camp[1] + dz], range, noise.rand(), 0.0);
    }
    // Rabbits in the green regions, deer and foxes towards the woods.
    for place in green {
        for _ in 0..4 {
            let home = around(&mut noise, heart(place), 6.0, 16.0);
            add(Kind::Rabbit, home, noise.range(1.5, 3.0), noise.rand(), 0.0);
        }
    }
    for place in [
        PlaceId::Grove,
        PlaceId::Grove,
        PlaceId::Lake,
        PlaceId::Meadow,
        PlaceId::River,
        PlaceId::Cliffs,
    ] {
        let home = around(&mut noise, heart(place), 12.0, 20.0);
        add(Kind::Deer, home, noise.range(3.0, 6.0), noise.rand(), 0.0);
    }
    for place in [PlaceId::Grove, PlaceId::Camp, PlaceId::Lake] {
        let home = around(&mut noise, heart(place), 10.0, 18.0);
        add(Kind::Fox, home, noise.range(5.0, 8.0), noise.rand(), 0.0);
    }
    // Flocks of birds circling over the land.
    for r in &REGIONS {
        if r.place == PlaceId::Cave {
            continue;
        }
        let centre = around(&mut noise, heart(r.place), 0.0, 12.0);
        let range = noise.range(9.0, 16.0);
        let height = noise.range(7.0, 11.0);
        let phase = noise.rand();
        for i in 0..4 {
            let home = [
                centre[0] + noise.range(-1.5, 1.5),
                centre[1] + noise.range(-1.5, 1.5),
            ];
            add(
                Kind::Bird,
                home,
                range + noise.range(-0.8, 0.8),
                phase + i as f32 * 0.012,
                height + noise.range(-0.6, 0.6),
            );
        }
    }
    // On and around the lake.
    let l = lake();
    for _ in 0..5 {
        add(
            Kind::Duck,
            l,
            noise.range(1.5, 4.5),
            noise.rand(),
            koru_core::world::POND.2 + 0.02,
        );
    }
    for _ in 0..3 {
        let a = noise.range(0.0, std::f32::consts::TAU);
        let r = noise.range(1.0, 4.0);
        add(
            Kind::Fish,
            [l[0] + a.cos() * r, l[1] + a.sin() * r],
            0.0,
            noise.rand(),
            koru_core::world::POND.2 + 0.02,
        );
    }
    for _ in 0..7 {
        let a = noise.range(0.0, std::f32::consts::TAU);
        let r = noise.range(7.0, 7.8);
        add(
            Kind::Frog,
            [l[0] + a.cos() * r, l[1] + a.sin() * r],
            0.0,
            noise.rand(),
            0.0,
        );
    }
    for _ in 0..3 {
        add(
            Kind::Dragonfly,
            l,
            noise.range(3.0, 6.0),
            noise.rand(),
            0.47,
        );
    }
    // Along the stream.
    let line = crate::open::stream();
    for i in 0..10 {
        let (p, level) = line[(i * 7 + 3) % line.len()];
        let kind = match i % 3 {
            0 => Kind::Fish,
            1 => Kind::Dragonfly,
            _ => Kind::Frog,
        };
        let (home, range) = match kind {
            // Frogs sit on the bank.
            Kind::Frog => ([p[0] + crate::open::STREAM_HALF + 0.9, p[1]], 0.0),
            Kind::Dragonfly => (p, 2.5),
            _ => (p, 0.0),
        };
        add(kind, home, range, noise.rand(), level);
    }
    // Ducks on the pools at both ends of the stream.
    for (p, level) in [line[0], line[line.len() - 1]] {
        for _ in 0..2 {
            add(Kind::Duck, p, noise.range(0.8, 1.8), noise.rand(), level);
        }
    }
    // Bees over the flowers of the meadows.
    for place in [
        PlaceId::Meadow,
        PlaceId::Camp,
        PlaceId::Meadow,
        PlaceId::River,
    ] {
        for _ in 0..3 {
            let home = around(&mut noise, heart(place), 4.0, 14.0);
            add(Kind::Bee, home, noise.range(0.5, 1.2), noise.rand(), 0.0);
        }
    }
    out
}

/// Facing the way of `d` (the front of every model is −Z).
fn facing(dx: f32, dz: f32) -> f32 {
    (-dx).atan2(-dz).to_degrees()
}

/// Away from the player when it comes closer than `shy` metres: how far, and which way.
fn flee(at: [f32; 2], player: [f32; 2], shy: f32, distance: f32) -> [f32; 2] {
    let (dx, dz) = (at[0] - player[0], at[1] - player[1]);
    let d = (dx * dx + dz * dz).sqrt().max(0.01);
    let k = (1.0 - smoothstep(shy * 0.4, shy, d)) * distance;
    [dx / d * k, dz / d * k]
}

/// Where `c` is at `time` (seconds), with the player at `player`.
pub fn spot(c: &Critter, time: f32, player: [f32; 2]) -> Spot {
    let tau = std::f32::consts::TAU;
    let t = time + c.phase * 100.0;
    let on_ground = |p: [f32; 2], lift: f32, yaw: f32| Spot {
        at: [p[0], ground_height(p[0], p[1]) + lift, p[1]],
        yaw,
        tilt: 0.0,
        hidden: false,
    };
    match c.kind {
        Kind::Rabbit => {
            // Hops around its burrow, a pause between hops; runs off when you come.
            let s = t * 0.7;
            let (n, f) = (s.floor(), s.fract());
            let hop = smoothstep(0.0, 0.35, f);
            let a = (n + hop) * 0.55;
            let base = [c.home[0] + a.cos() * c.range, c.home[1] + a.sin() * c.range];
            let away = flee(base, player, 6.0, 5.0);
            let p = [base[0] + away[0], base[1] + away[1]];
            let lift = if f < 0.35 {
                (f / 0.35 * std::f32::consts::PI).sin() * 0.22
            } else {
                0.0
            };
            on_ground(p, lift, facing(-a.sin(), a.cos()))
        }
        Kind::Deer | Kind::Fox => {
            // Walks slowly round its range, stops to graze or to sit; keeps its distance.
            let (speed, shy, run) = if c.kind == Kind::Deer {
                (0.12, 9.0, 7.0)
            } else {
                (0.2, 7.0, 6.0)
            };
            let cycle = 10.0;
            let k = (t / cycle).floor();
            let f = (t / cycle).fract();
            let walked = k * 0.6 + smoothstep(0.0, 0.6, f) * 0.6;
            let a = walked * speed * cycle;
            let base = [c.home[0] + a.cos() * c.range, c.home[1] + a.sin() * c.range];
            let away = flee(base, player, shy, run);
            let p = [base[0] + away[0], base[1] + away[1]];
            let mut s = on_ground(p, 0.0, facing(-a.sin(), a.cos()));
            if away[0].abs() + away[1].abs() > 0.5 {
                s.yaw = facing(away[0], away[1]);
            }
            s
        }
        Kind::Bird => {
            // Circles high up, rising and falling a little.
            let a = t * 0.32;
            let x = c.home[0] + a.cos() * c.range;
            let z = c.home[1] + a.sin() * c.range;
            let ground = ground_height(c.home[0], c.home[1]);
            Spot {
                at: [x, ground + c.height + (t * 0.5).sin() * 0.8, z],
                yaw: facing(-a.sin(), a.cos()),
                tilt: (t * 0.5).cos() * 8.0,
                hidden: false,
            }
        }
        Kind::Duck => {
            let a = t * 0.12 + (t * 0.05).sin();
            let p = [c.home[0] + a.cos() * c.range, c.home[1] + a.sin() * c.range];
            Spot {
                at: [p[0], c.height + (t * 1.7).sin() * 0.015, p[1]],
                yaw: facing(-a.sin(), a.cos()),
                tilt: 0.0,
                hidden: false,
            }
        }
        Kind::Fish => {
            // Under the water, then a leap every few seconds.
            let period = 4.5 + c.phase * 3.0;
            let f = t.rem_euclid(period);
            let dir = c.phase * tau;
            let (dx, dz) = (dir.cos(), dir.sin());
            if f > 0.9 {
                return Spot {
                    at: [c.home[0], c.height - 0.6, c.home[1]],
                    yaw: facing(dx, dz),
                    tilt: 0.0,
                    hidden: true,
                };
            }
            let k = f / 0.9;
            let along = (k - 0.5) * 1.3;
            Spot {
                at: [
                    c.home[0] + dx * along,
                    c.height - 0.15 + (k * std::f32::consts::PI).sin() * 0.7,
                    c.home[1] + dz * along,
                ],
                yaw: facing(dx, dz),
                tilt: (k - 0.5) * 120.0,
                hidden: false,
            }
        }
        Kind::Frog => {
            // Sits on the bank; now and then a little hop on the spot.
            let f = t.rem_euclid(5.0);
            let lift = if f < 0.4 {
                (f / 0.4 * std::f32::consts::PI).sin() * 0.18
            } else {
                0.0
            };
            on_ground(c.home, lift, c.phase * 360.0)
        }
        Kind::Dragonfly => {
            let x = c.home[0] + (t * 0.7).sin() * c.range + (t * 2.9).sin() * 0.25;
            let z = c.home[1] + (t * 0.53).cos() * c.range * 0.6 + (t * 3.3).cos() * 0.2;
            let dx = (t * 0.7).cos() * 0.7 * c.range;
            let dz = -(t * 0.53).sin() * 0.53 * c.range * 0.6;
            Spot {
                at: [x, c.height + 0.55 + (t * 1.9).sin() * 0.12, z],
                yaw: facing(dx, dz),
                tilt: 0.0,
                hidden: false,
            }
        }
        Kind::Bee => {
            let a = t * 2.1;
            let x = c.home[0] + a.cos() * c.range + (t * 0.4).sin() * 0.6;
            let z = c.home[1] + (a * 1.3).sin() * c.range * 0.7;
            Spot {
                at: [x, ground_height(x, z) + 0.55 + (t * 3.0).sin() * 0.12, z],
                yaw: facing(-a.sin(), a.cos()),
                tilt: 0.0,
                hidden: false,
            }
        }
    }
}

/// Soft shading from dark underneath to light on top, like the other models.
fn shaded(m: Mesh, top: f32) -> Mesh {
    crate::nature::volume(m, 0.0, top, 0.7, 1.12)
}

fn shadow(radius: f32) -> Part {
    Part::fixed(
        "shadow",
        Mesh::default().with(
            &Mesh::disc(radius, glow(hex("#0d2a22")), 12),
            Place::at([0.0, 0.015, 0.0]),
        ),
    )
}

fn eyes(m: &mut Mesh, y: f32, z: f32, apart: f32, size: f32) {
    for side in [-1.0, 1.0] {
        m.add(
            &Mesh::sphere(size, hex("#1a1a22"), 6),
            Place::at([side * apart, y, z]),
        );
    }
}

/// A pair of wings beating around the shoulders at `y`.
fn wings(parts: &mut Vec<Part>, y: f32, z: f32, span: f32, color: Rgba, fast: bool) {
    for side in [-1.0f32, 1.0] {
        let wing = Mesh::default().with(
            &Mesh::ellipsoid([span, 0.012, span * 0.4], color, 8),
            Place::at([side * span * 0.9, y, z]),
        );
        let amount = if fast { side * 1.6 } else { side * 1.4 };
        parts.push(Part::moving(
            if side < 0.0 { "wing_l" } else { "wing_r" },
            [side * 0.02, y, z],
            wing,
            Anim::Flap,
            0.0,
            amount,
        ));
    }
}

/// The model of an animal, its feet at the origin, facing −Z.
pub fn model(kind: Kind) -> Model {
    let mut parts = Vec::new();
    match kind {
        Kind::Rabbit => {
            let fur = hex("#c9a27e");
            let mut m = Mesh::ellipsoid([0.15, 0.13, 0.21], fur, 10)
                .paint(|p, c| if p[1] < -0.05 { hex("#f2e6d8") } else { c });
            m = Mesh::default().with(&m, Place::at([0.0, 0.14, 0.02]));
            m.add(&Mesh::sphere(0.1, fur, 10), Place::at([0.0, 0.26, -0.17]));
            m.add(
                &Mesh::sphere(0.05, hex("#ffffff"), 6),
                Place::at([0.0, 0.18, 0.22]),
            );
            m.add(
                &Mesh::sphere(0.018, hex("#ff9aa8"), 4),
                Place::at([0.0, 0.25, -0.27]),
            );
            eyes(&mut m, 0.29, -0.23, 0.06, 0.018);
            parts.push(Part::fixed("body", shaded(m, 0.4)));
            for side in [-1.0f32, 1.0] {
                let ear = Mesh::default().with(
                    &Mesh::ellipsoid([0.03, 0.12, 0.015], fur, 6)
                        .paint(|p, c| if p[2] < -0.005 { hex("#f4c4c8") } else { c }),
                    Place::at([side * 0.045, 0.43, -0.15]).rot([0.0, 0.0, side * -10.0]),
                );
                parts.push(Part::moving(
                    "ear",
                    [side * 0.04, 0.33, -0.15],
                    ear,
                    Anim::Sway,
                    side * 0.2 + 0.5,
                    1.2,
                ));
            }
            parts.push(shadow(0.2));
        }
        Kind::Deer | Kind::Fox => {
            let deer = kind == Kind::Deer;
            let (coat, belly, s) = if deer {
                (hex("#b5784a"), hex("#f2e2cc"), 1.0)
            } else {
                (hex("#e8823a"), hex("#ffffff"), 0.55)
            };
            let leg_c = if deer { hex("#8a5a38") } else { hex("#2a2222") };
            let mut m = Mesh::ellipsoid([0.22 * s, 0.24 * s, 0.5 * s], coat, 12)
                .paint(move |p, c| if p[1] < -0.12 * s { belly } else { c });
            m = Mesh::default().with(&m, Place::at([0.0, 0.85 * s, 0.0]));
            for (x, z) in [(-0.13, -0.32), (0.13, -0.32), (-0.13, 0.32), (0.13, 0.32)] {
                m.add(
                    &Mesh::frustum(0.035 * s, 0.03 * s, 0.75 * s, leg_c, coat, 6),
                    Place::at([x * s, 0.0, z * s]),
                );
            }
            // The neck and the head, a little forward and up.
            m.add(
                &Mesh::frustum(0.09 * s, 0.07 * s, 0.45 * s, coat, coat, 8),
                Place::at([0.0, 0.95 * s, -0.4 * s]).rot([-35.0, 0.0, 0.0]),
            );
            let head = [0.0, 1.32 * s, -0.66 * s];
            m.add(
                &Mesh::ellipsoid([0.1 * s, 0.1 * s, 0.17 * s], coat, 10),
                Place::at(head),
            );
            m.add(
                &Mesh::sphere(0.035 * s, hex("#1a1a22"), 6),
                Place::at([0.0, head[1] - 0.02 * s, head[2] - 0.17 * s]),
            );
            eyes(
                &mut m,
                head[1] + 0.04 * s,
                head[2] - 0.06 * s,
                0.08 * s,
                0.022 * s,
            );
            for side in [-1.0f32, 1.0] {
                m.add(
                    &Mesh::ellipsoid([0.04 * s, 0.09 * s, 0.02 * s], coat, 6),
                    Place::at([side * 0.09 * s, head[1] + 0.11 * s, head[2] + 0.06 * s]).rot([
                        0.0,
                        0.0,
                        side * -35.0,
                    ]),
                );
            }
            if deer {
                // Antlers.
                for side in [-1.0f32, 1.0] {
                    let antler = hex("#e8d8b8");
                    let base = [side * 0.05, head[1] + 0.1, head[2] + 0.04];
                    m.add(
                        &Mesh::frustum(0.015, 0.01, 0.3, antler, antler, 5),
                        Place::at(base).rot([10.0, 0.0, side * -25.0]),
                    );
                    m.add(
                        &Mesh::frustum(0.012, 0.008, 0.16, antler, antler, 5),
                        Place::at([base[0] + side * 0.06, base[1] + 0.14, base[2]]).rot([
                            -30.0,
                            0.0,
                            side * 15.0,
                        ]),
                    );
                }
            } else {
                // The fox's bushy tail, white at the tip.
                let tail = Mesh::ellipsoid([0.09, 0.09, 0.3], coat, 10)
                    .paint(|p, c| if p[2] > 0.18 { hex("#ffffff") } else { c });
                m.add(
                    &tail,
                    Place::at([0.0, 0.5 * s + 0.1, 0.5 * s + 0.18]).rot([-25.0, 0.0, 0.0]),
                );
            }
            parts.push(Part::fixed("body", shaded(m, 1.5 * s)));
            parts.push(shadow(0.45 * s));
        }
        Kind::Bird => {
            let mut m = Mesh::ellipsoid([0.08, 0.08, 0.17], hex("#f4f6fa"), 8)
                .paint(|p, c| if p[1] > 0.03 { hex("#7a8aa8") } else { c });
            m.add(
                &Mesh::sphere(0.065, hex("#7a8aa8"), 8),
                Place::at([0.0, 0.05, -0.16]),
            );
            m.add(
                &Mesh::cone(0.022, 0.08, hex("#ffb347"), hex("#ffb347"), 5),
                Place::at([0.0, 0.04, -0.21]).rot([-90.0, 0.0, 0.0]),
            );
            m.add(
                &Mesh::ellipsoid([0.07, 0.01, 0.1], hex("#5a6a88"), 6),
                Place::at([0.0, 0.02, 0.18]),
            );
            parts.push(Part::fixed("body", m));
            wings(&mut parts, 0.03, 0.0, 0.26, hex("#8a9ab8"), false);
        }
        Kind::Duck => {
            let mut m = Mesh::ellipsoid([0.13, 0.1, 0.22], hex("#9a7a5a"), 10)
                .paint(|p, c| if p[1] > 0.04 { hex("#c8b8a0") } else { c });
            m = Mesh::default().with(&m, Place::at([0.0, 0.05, 0.0]));
            m.add(
                &Mesh::sphere(0.085, hex("#2f8a5a"), 8),
                Place::at([0.0, 0.22, -0.16]),
            );
            m.add(
                &Mesh::ellipsoid([0.04, 0.015, 0.06], hex("#ffb347"), 6),
                Place::at([0.0, 0.2, -0.26]),
            );
            m.add(
                &Mesh::ellipsoid([0.05, 0.04, 0.05], hex("#f4f0e8"), 6),
                Place::at([0.0, 0.13, -0.13]),
            );
            eyes(&mut m, 0.25, -0.22, 0.05, 0.015);
            m.add(
                &Mesh::cone(0.06, 0.08, hex("#6a5a4a"), hex("#6a5a4a"), 5),
                Place::at([0.0, 0.1, 0.2]).rot([70.0, 0.0, 0.0]),
            );
            parts.push(Part::fixed("body", shaded(m, 0.3)));
        }
        Kind::Fish => {
            let mut m = Mesh::ellipsoid([0.05, 0.08, 0.2], hex("#ff9a4a"), 8)
                .paint(|p, c| if p[1] < -0.02 { hex("#fff2e0") } else { c });
            m.add(
                &Mesh::ellipsoid([0.01, 0.08, 0.06], hex("#ff7a2a"), 6),
                Place::at([0.0, 0.0, 0.23]),
            );
            eyes(&mut m, 0.02, -0.14, 0.04, 0.012);
            parts.push(Part::fixed("body", m));
        }
        Kind::Frog => {
            let skin = hex("#5fbf4a");
            let mut m = Mesh::ellipsoid([0.08, 0.055, 0.09], skin, 8)
                .paint(|p, c| if p[1] < -0.02 { hex("#e8f0b0") } else { c });
            m = Mesh::default().with(&m, Place::at([0.0, 0.05, 0.0]));
            for side in [-1.0f32, 1.0] {
                m.add(
                    &Mesh::sphere(0.03, skin, 6),
                    Place::at([side * 0.04, 0.1, -0.05]),
                );
                m.add(
                    &Mesh::sphere(0.016, hex("#1a1a22"), 4),
                    Place::at([side * 0.045, 0.115, -0.07]),
                );
                m.add(
                    &Mesh::ellipsoid([0.035, 0.02, 0.06], skin, 6),
                    Place::at([side * 0.08, 0.02, 0.04]),
                );
            }
            parts.push(Part::fixed("body", shaded(m, 0.15)));
            parts.push(shadow(0.1));
        }
        Kind::Dragonfly => {
            let mut m = Mesh::frustum(0.012, 0.006, 0.26, hex("#2fa8c8"), hex("#6fe0e8"), 5);
            m = Mesh::default().with(&m, Place::at([0.0, 0.0, -0.06]).rot([90.0, 0.0, 0.0]));
            m.add(
                &Mesh::sphere(0.025, hex("#2f6ac8"), 6),
                Place::at([0.0, 0.0, -0.08]),
            );
            parts.push(Part::fixed("body", m));
            wings(
                &mut parts,
                0.01,
                -0.04,
                0.11,
                mix(hex("#dff6ff"), hex("#ffffff"), 0.5),
                true,
            );
        }
        Kind::Bee => {
            let mut m = Mesh::ellipsoid([0.035, 0.035, 0.05], hex("#ffcf3a"), 8).paint(|p, c| {
                if (p[2] * 60.0).sin() > 0.3 {
                    hex("#2a2222")
                } else {
                    c
                }
            });
            m.add(
                &Mesh::sphere(0.022, hex("#2a2222"), 6),
                Place::at([0.0, 0.0, -0.05]),
            );
            parts.push(Part::fixed("body", m));
            wings(&mut parts, 0.03, 0.0, 0.05, hex("#ffffff"), true);
        }
    }
    Model {
        parts,
        environment: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_world_is_full_of_life() {
        let all = critters();
        for kind in Kind::ALL {
            assert!(all.iter().any(|c| c.kind == kind), "{kind:?}");
            assert!(model(kind).vertex_count() > 20, "{kind:?}");
        }
        assert!(all.len() > 60);
        // The same animals every time, moving with time.
        assert_eq!(all, critters());
        let rabbit = all.iter().find(|c| c.kind == Kind::Rabbit).unwrap();
        let far = [1000.0, 1000.0];
        assert_ne!(spot(rabbit, 0.0, far).at, spot(rabbit, 3.0, far).at);
        // A rabbit keeps away from the player.
        let s = spot(rabbit, 1.0, far);
        let near = spot(rabbit, 1.0, [s.at[0] + 0.5, s.at[2]]);
        assert!(near.at[0] < s.at[0] - 1.0);
        // Fish are mostly under the water, leaping now and then.
        let fish = all.iter().find(|c| c.kind == Kind::Fish).unwrap();
        let seen = (0..100)
            .filter(|i| !spot(fish, *i as f32 * 0.1, far).hidden)
            .count();
        assert!(seen > 3 && seen < 50);
    }
}
