//! The buildings of the villages, the town and the houses alone (see
//! `koru_core::story`): cottages in eight styles (walls, timber, roofs), the town hall,
//! the well, the fountain, the market stalls and the lighthouse. Low-poly, flat-shaded,
//! like the rest of the world.

use koru_core::story::{Building, BuildingKind};

use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, mix, normalize};

/// A box `w` × `h` × `d` (metres), standing on the origin, with flat faces.
pub fn cuboid(w: f32, h: f32, d: f32, color: Rgba) -> Mesh {
    let (x, z) = (w / 2.0, d / 2.0);
    let faces: [([V3; 4], V3); 6] = [
        (
            [[-x, 0.0, -z], [x, 0.0, -z], [x, h, -z], [-x, h, -z]],
            [0.0, 0.0, -1.0],
        ),
        (
            [[x, 0.0, z], [-x, 0.0, z], [-x, h, z], [x, h, z]],
            [0.0, 0.0, 1.0],
        ),
        (
            [[-x, 0.0, z], [-x, 0.0, -z], [-x, h, -z], [-x, h, z]],
            [-1.0, 0.0, 0.0],
        ),
        (
            [[x, 0.0, -z], [x, 0.0, z], [x, h, z], [x, h, -z]],
            [1.0, 0.0, 0.0],
        ),
        (
            [[-x, h, -z], [x, h, -z], [x, h, z], [-x, h, z]],
            [0.0, 1.0, 0.0],
        ),
        (
            [[-x, 0.0, z], [x, 0.0, z], [x, 0.0, -z], [-x, 0.0, -z]],
            [0.0, -1.0, 0.0],
        ),
    ];
    let mut m = Mesh::default();
    for (corners, n) in faces {
        let base = m.positions.len() as u32;
        for c in corners {
            m.positions.push(c);
            m.normals.push(n);
            m.colors.push(color);
        }
        m.indices
            .extend([base, base + 2, base + 1, base, base + 3, base + 2]);
    }
    m
}

/// A gable roof over a `w` × `d` footprint, its ridge along X, `h` high, overhanging.
fn roof(w: f32, d: f32, h: f32, color: Rgba, gable: Rgba) -> Mesh {
    let (x, z) = (w / 2.0 + 0.35, d / 2.0 + 0.4);
    let mut m = Mesh::default();
    let mut quad = |c: [V3; 4], col: Rgba| {
        let n = {
            let u = [c[1][0] - c[0][0], c[1][1] - c[0][1], c[1][2] - c[0][2]];
            let v = [c[3][0] - c[0][0], c[3][1] - c[0][1], c[3][2] - c[0][2]];
            normalize([
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ])
        };
        let base = m.positions.len() as u32;
        for p in c {
            m.positions.push(p);
            m.normals.push(n);
            m.colors.push(col);
        }
        m.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    };
    // The two slopes, and their undersides.
    quad(
        [[-x, -0.1, -z], [-x, h, 0.0], [x, h, 0.0], [x, -0.1, -z]],
        color,
    );
    quad(
        [[x, -0.1, z], [x, h, 0.0], [-x, h, 0.0], [-x, -0.1, z]],
        mix(color, hex("#000000"), 0.08),
    );
    // The gables, under the roof.
    let (gx, gz) = (w / 2.0, d / 2.0);
    for side in [-1.0f32, 1.0] {
        let base = m.positions.len() as u32;
        let n = [side, 0.0, 0.0];
        for p in [
            [side * gx, 0.0, -gz],
            [side * gx, h - 0.1, 0.0],
            [side * gx, 0.0, gz],
        ] {
            m.positions.push(p);
            m.normals.push(n);
            m.colors.push(gable);
        }
        m.indices.extend([base, base + 1, base + 2]);
    }
    m
}

/// Walls, timber and roof colours of the eight styles of house.
const STYLES: [(&str, &str, &str); 8] = [
    ("#f2e8d5", "#b5543a", "#6b4a32"),
    ("#e9dcc0", "#5a6470", "#5a3e2b"),
    ("#f5f0e6", "#3f6b4e", "#7a5236"),
    ("#e8c9a0", "#a0432f", "#5c4030"),
    ("#dfe8ee", "#4f5a8a", "#6b4a32"),
    ("#f0d9d2", "#8a4a3a", "#4e3a2c"),
    ("#e6e2cf", "#6e5a3e", "#3e2e22"),
    ("#f3e3b8", "#b5543a", "#7a5a3a"),
];

/// A cottage: a stone base, walls, timber at the corners for some, a door with its step,
/// windows with shutters and sills, a roof and a chimney. Door towards −Z.
fn house(style: u8, big: bool) -> Mesh {
    let (walls, roof_c, wood) = STYLES[usize::from(style) % STYLES.len()];
    let (walls, roof_c, wood) = (hex(walls), hex(roof_c), hex(wood));
    let stone = hex("#9a958c");
    let (w, d, h) = if big {
        (8.5, 6.5, 4.6)
    } else {
        (5.6, 4.6, 2.8)
    };
    let mut m = Mesh::default();
    m.add(
        &cuboid(w + 0.3, 0.45, d + 0.3, stone),
        Place::at([0.0, -0.3, 0.0]),
    );
    m.add(&cuboid(w, h, d, walls), Place::at([0.0, 0.15, 0.0]));
    if style.is_multiple_of(2) || big {
        // Timber at the corners and under the roof.
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            m.add(
                &cuboid(0.22, h, 0.22, wood),
                Place::at([x * w / 2.0, 0.15, z * d / 2.0]),
            );
        }
        m.add(
            &cuboid(w + 0.05, 0.2, 0.18, wood),
            Place::at([0.0, 0.15 + h - 0.2, -d / 2.0]),
        );
        if big {
            m.add(
                &cuboid(w + 0.05, 0.18, 0.16, wood),
                Place::at([0.0, 0.15 + h / 2.0, -d / 2.0]),
            );
        }
    }
    // The door, its frame and its step.
    let door_w = if big { 1.6 } else { 1.0 };
    m.add(
        &cuboid(door_w + 0.3, 2.15, 0.12, wood),
        Place::at([0.0, 0.15, -d / 2.0 - 0.02]),
    );
    m.add(
        &cuboid(door_w, 1.95, 0.14, mix(wood, hex("#000000"), 0.25)),
        Place::at([0.0, 0.15, -d / 2.0 - 0.04]),
    );
    m.add(
        &cuboid(0.12, 0.12, 0.06, hex("#e0b84a")),
        Place::at([door_w * 0.3, 1.1, -d / 2.0 - 0.12]),
    );
    m.add(
        &cuboid(door_w + 0.6, 0.18, 0.6, stone),
        Place::at([0.0, -0.05, -d / 2.0 - 0.3]),
    );
    // Windows: glass that catches the light, shutters, sills; on the front and the sides.
    let glass = glow(mix(hex("#ffe7a8"), hex("#9fc9e8"), 0.55));
    let window = |m: &mut Mesh, at: V3, yaw: f32| {
        let mut w = Mesh::default();
        w.add(&cuboid(0.95, 0.95, 0.08, wood), Place::at([0.0, 0.0, 0.0]));
        w.add(
            &cuboid(0.75, 0.75, 0.1, glass),
            Place::at([0.0, 0.1, -0.02]),
        );
        w.add(
            &cuboid(0.06, 0.75, 0.12, wood),
            Place::at([0.0, 0.1, -0.03]),
        );
        w.add(
            &cuboid(1.1, 0.1, 0.25, stone),
            Place::at([0.0, -0.05, -0.08]),
        );
        for side in [-1.0f32, 1.0] {
            w.add(
                &cuboid(0.4, 0.85, 0.06, roof_c),
                Place::at([side * 0.72, 0.05, -0.04]),
            );
        }
        m.add(&w, Place::at(at).rot([0.0, yaw, 0.0]));
    };
    let floors: &[f32] = if big { &[1.0, 3.0] } else { &[1.1] };
    for &y in floors {
        for x in [-1.0f32, 1.0] {
            window(&mut m, [x * w * 0.3, y, -d / 2.0 - 0.02], 0.0);
        }
        window(&mut m, [-w / 2.0 - 0.02, y, 0.0], 90.0);
        window(&mut m, [w / 2.0 + 0.02, y, 0.0], -90.0);
    }
    // The roof and the chimney.
    let rh = if big { 2.6 } else { 1.9 };
    m.add(
        &roof(w, d, rh, roof_c, walls),
        Place::at([0.0, 0.15 + h, 0.0]),
    );
    m.add(
        &cuboid(0.6, rh + 0.9, 0.6, mix(stone, hex("#7a5a4a"), 0.4)),
        Place::at([w * 0.28, 0.15 + h, d * 0.18]),
    );
    m
}

fn well() -> Mesh {
    let stone = hex("#a39d92");
    let wood = hex("#6b4a32");
    let mut m = Mesh::default();
    m.add(
        &Mesh::frustum(1.0, 1.05, 0.9, stone, mix(stone, hex("#ffffff"), 0.1), 10),
        Place::at([0.0; 3]),
    );
    m.add(
        &Mesh::disc(0.85, glow(hex("#3a6a8a")), 10),
        Place::at([0.0, 0.7, 0.0]),
    );
    for side in [-1.0f32, 1.0] {
        m.add(
            &cuboid(0.15, 2.0, 0.15, wood),
            Place::at([side * 0.85, 0.8, 0.0]),
        );
    }
    m.add(&cuboid(2.0, 0.12, 0.12, wood), Place::at([0.0, 2.3, 0.0]));
    m.add(
        &roof(1.6, 1.4, 0.7, hex("#b5543a"), wood),
        Place::at([0.0, 2.6, 0.0]),
    );
    m.add(
        &Mesh::frustum(0.18, 0.15, 0.3, wood, wood, 8),
        Place::at([0.0, 1.5, 0.0]),
    );
    m
}

fn fountain() -> Mesh {
    let stone = hex("#b9b2a5");
    let water = glow(hex("#5fb0d8"));
    let mut m = Mesh::default();
    m.add(
        &Mesh::frustum(2.6, 2.7, 0.6, stone, stone, 16),
        Place::at([0.0; 3]),
    );
    m.add(&Mesh::disc(2.35, water, 16), Place::at([0.0, 0.5, 0.0]));
    m.add(
        &Mesh::frustum(0.35, 0.45, 1.6, stone, stone, 10),
        Place::at([0.0, 0.5, 0.0]),
    );
    m.add(
        &Mesh::frustum(1.0, 0.6, 0.35, stone, stone, 12),
        Place::at([0.0, 1.9, 0.0]),
    );
    m.add(&Mesh::disc(0.85, water, 12), Place::at([0.0, 2.2, 0.0]));
    m.add(
        &Mesh::sphere(0.25, glow(hex("#a8e0f5")), 8),
        Place::at([0.0, 2.55, 0.0]),
    );
    m
}

fn stall(colour: u8) -> Mesh {
    let wood = hex("#7a5236");
    let awning = [
        ("#e85a5a", "#f5efe0"),
        ("#4f86c6", "#f5efe0"),
        ("#3f8a5a", "#f2d36b"),
        ("#e2903a", "#f5efe0"),
    ][usize::from(colour) % 4];
    let mut m = Mesh::default();
    m.add(&cuboid(2.6, 0.9, 1.2, wood), Place::at([0.0; 3]));
    for (x, z) in [(-1.2, -0.55), (1.2, -0.55), (-1.2, 0.55), (1.2, 0.55)] {
        m.add(&cuboid(0.1, 2.3, 0.1, wood), Place::at([x, 0.0, z]));
    }
    for k in 0..6 {
        let c = if k % 2 == 0 { awning.0 } else { awning.1 };
        m.add(
            &cuboid(0.47, 0.06, 1.6, hex(c)),
            Place::at([-1.18 + k as f32 * 0.47, 2.3, 0.0]).rot([-10.0, 0.0, 0.0]),
        );
    }
    // Fruit and vegetables on the table.
    for (i, c) in ["#e85a5a", "#f2c94c", "#7ac36a", "#e2903a", "#a84a8a"]
        .iter()
        .enumerate()
    {
        m.add(
            &Mesh::sphere(0.16, hex(c), 6),
            Place::at([-0.9 + i as f32 * 0.45, 1.02, -0.2]),
        );
    }
    m
}

fn tower() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..5 {
        let c = if k % 2 == 0 { "#f5f0e6" } else { "#c8443a" };
        let r0 = 1.8 - k as f32 * 0.22;
        m.add(
            &Mesh::frustum(r0, r0 - 0.22, 2.4, hex(c), hex(c), 12),
            Place::at([0.0, k as f32 * 2.4, 0.0]),
        );
    }
    m.add(
        &Mesh::frustum(
            1.0,
            1.0,
            1.3,
            glow(hex("#ffe9a0")),
            glow(hex("#ffe9a0")),
            10,
        ),
        Place::at([0.0, 12.0, 0.0]),
    );
    m.add(
        &Mesh::cone(1.3, 1.4, hex("#3a3a44"), hex("#3a3a44"), 10),
        Place::at([0.0, 13.3, 0.0]),
    );
    m
}

/// An arena: a round floor of sand with a ring in the colour of its element, a low stone
/// wall open towards −Z and +Z, and pillars with flags all around.
fn arena(colour: u8) -> Mesh {
    let flag = hex([
        "#5fae4e", "#9a8a6a", "#f2d36b", "#4f86c6", "#e2603a", "#a8d8ea", "#e88ac6", "#bfe6f5",
        "#ffe23a", "#6a52c0",
    ][usize::from(colour) % 10]);
    let sand = hex("#dcc89e");
    let stone = hex("#b9b2a5");
    let mut m = Mesh::default();
    m.add(
        &Mesh::frustum(12.8, 12.5, 0.25, stone, sand, 32),
        Place::at([0.0; 3]),
    );
    // The ring in the middle, where the creatures meet.
    m.add(&Mesh::disc(4.2, flag, 32), Place::at([0.0, 0.26, 0.0]));
    m.add(&Mesh::disc(3.8, sand, 32), Place::at([0.0, 0.27, 0.0]));
    m.add(&Mesh::disc(0.9, flag, 16), Place::at([0.0, 0.28, 0.0]));
    // The wall, in 20 stones; two gaps let people in.
    let n = 20;
    for i in 0..n {
        let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
        let (sx, cz) = (a.sin(), a.cos());
        if cz.abs() > 0.95 {
            continue;
        }
        m.add(
            &cuboid(3.6, 1.0, 0.6, stone),
            Place::at([sx * 13.4, 0.0, cz * 13.4]).rot([0.0, a.to_degrees(), 0.0]),
        );
    }
    // Pillars with a flag on top.
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU + std::f32::consts::FRAC_PI_8;
        let (x, z) = (a.sin() * 14.2, a.cos() * 14.2);
        m.add(
            &Mesh::frustum(0.4, 0.3, 3.4, stone, stone, 8),
            Place::at([x, 0.0, z]),
        );
        m.add(
            &cuboid(0.06, 3.0, 0.06, hex("#7a5236")),
            Place::at([x, 3.4, z]),
        );
        m.add(&cuboid(0.05, 0.8, 1.2, flag), Place::at([x, 5.4, z + 0.62]));
    }
    m
}

/// A building, as a mesh standing on the origin, its door towards −Z.
pub fn building(b: &Building) -> Mesh {
    match b.kind {
        BuildingKind::House(style) => house(style, false),
        BuildingKind::Hall => house(1, true),
        BuildingKind::Well => well(),
        BuildingKind::Fountain => fountain(),
        BuildingKind::Stall(c) => stall(c),
        BuildingKind::Tower => tower(),
        BuildingKind::Arena(colour) => arena(colour),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use koru_core::story::{buildings, settlement};

    #[test]
    fn a_town_is_built_of_houses_a_fountain_stalls_and_a_lighthouse() {
        let port = settlement(koru_core::story::PORT_KORU).unwrap();
        let mut town = Mesh::default();
        for b in buildings(&port) {
            let m = building(&b);
            assert!(m.vertex_count() > 20);
            assert_eq!(m.positions.len(), m.colors.len());
            town.add(&m, Place::at([0.0; 3]));
        }
        assert!(town.vertex_count() < 40_000, "{}", town.vertex_count());
    }
}
