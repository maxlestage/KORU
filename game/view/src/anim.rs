//! Animations: a pose (offset, rotation, scale) for a kind of motion at a given time.
//! The engine calls [`pose`] every frame for every moving part; the same function animates the
//! previews. Calm mode (`reduce motion`) only keeps what tells the story.

use serde::Serialize;

/// The motions of the parts of a model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(u32)]
pub enum Anim {
    None = 0,
    /// The body breathes.
    Breathe = 1,
    /// Eyes close briefly every few seconds.
    Blink = 2,
    /// A tail swings.
    Wag = 3,
    /// Wings beat.
    Flap = 4,
    /// Ears, leaves and grass lean in the wind.
    Sway = 5,
    /// Flames dance.
    Flicker = 6,
    /// Floats up and down.
    Float = 7,
    /// Turns slowly.
    Spin = 8,
    /// Water moves.
    Ripple = 9,
    /// Effect: hit.
    Shake = 10,
    /// Effect: a happy hop.
    Hop = 11,
    /// Effect: evolution.
    Pop = 12,
    /// Effect: hearts and sparkles rise and fade.
    Rise = 13,
    /// Twinkles.
    Twinkle = 14,
    /// Effect: an attack: a spring forward, then back.
    Lunge = 15,
    /// Legs and arms swing while walking.
    Walk = 16,
    /// Rain: falls, and starts again from the top.
    Fall = 17,
}

impl Anim {
    pub fn from_u32(n: u32) -> Anim {
        use Anim::*;
        [
            None, Breathe, Blink, Wag, Flap, Sway, Flicker, Float, Spin, Ripple, Shake, Hop, Pop,
            Rise, Twinkle, Lunge, Walk, Fall,
        ]
        .get(n as usize)
        .copied()
        .unwrap_or(None)
    }

    /// The motions that only decorate, stopped in calm mode.
    pub fn decorative(self) -> bool {
        matches!(
            self,
            Anim::Flap
                | Anim::Sway
                | Anim::Flicker
                | Anim::Float
                | Anim::Spin
                | Anim::Ripple
                | Anim::Twinkle
                | Anim::Fall
        )
    }
}

/// A pose: offset `[x, y, z]`, rotation `[x, y, z]` (Euler degrees), scale `[x, y, z]`.
pub type Pose = [f32; 9];

pub const REST: Pose = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0];

/// How long a drop of rain takes to fall, and how far (from the top of the rain).
pub const FALL_SECONDS: f32 = 0.75;
pub const FALL_METRES: f32 = 7.0;

/// The pose of a part. `phase` (0 to 1) shifts it in time so that parts do not move
/// together; `amount` scales it (negative mirrors it: the right wing, the right ear).
/// For effects, `time` is the time since the effect started.
pub fn pose(anim: Anim, phase: f32, amount: f32, time: f32) -> Pose {
    let tau = std::f32::consts::TAU;
    let t = time + phase * 7.0;
    let mut p = REST;
    match anim {
        Anim::None => {}
        Anim::Breathe => {
            let s = (t * tau / 3.2).sin() * 0.03 * amount;
            p[6] = 1.0 - s * 0.5;
            p[7] = 1.0 + s;
            p[8] = 1.0 - s * 0.5;
        }
        Anim::Blink => {
            let cycle = t.rem_euclid(4.3);
            if cycle > 4.15 {
                p[7] = 0.12;
            }
        }
        Anim::Wag => p[5] = (t * tau / 1.6).sin() * 14.0 * amount,
        Anim::Flap => p[5] = (t * tau * 2.2).sin() * 24.0 * amount,
        Anim::Walk => p[3] = (time * tau * 1.7).sin() * 30.0 * amount,
        Anim::Sway => p[5] = (t * tau / 3.0).sin() * 7.0 * amount,
        Anim::Flicker => {
            let s = (t * tau * 1.7).sin() * 0.5 + (t * tau * 2.9).sin() * 0.5;
            p[7] = 1.0 + s * 0.14 * amount;
            p[6] = 1.0 - s * 0.06 * amount;
            p[8] = p[6];
            p[5] = (t * tau * 1.3).sin() * 4.0 * amount;
        }
        Anim::Float => p[1] = (t * tau / 4.0).sin() * 0.08 * amount,
        Anim::Spin => p[4] = t * 20.0 * amount,
        Anim::Ripple => {
            p[1] = (t * tau / 2.5).sin() * 0.02 * amount;
            p[6] = 1.0 + (t * tau / 2.5).cos() * 0.01;
        }
        Anim::Shake => {
            let fade = (1.0 - time / 0.45).max(0.0);
            p[0] = (time * tau * 9.0).sin() * 0.07 * fade * amount;
            p[5] = (time * tau * 9.0).cos() * 5.0 * fade * amount;
        }
        Anim::Hop => {
            let k = (time / 0.5).min(1.0);
            p[1] = (k * std::f32::consts::PI).sin() * 0.3 * amount;
            let squash = if k < 0.15 || (k > 0.85 && k < 1.0) {
                0.08
            } else {
                0.0
            };
            p[7] = 1.0 - squash;
            p[6] = 1.0 + squash * 0.5;
            p[8] = p[6];
        }
        Anim::Pop => {
            let k = (time / 1.0).min(1.0);
            let s = 1.0 + (k * std::f32::consts::PI).sin() * 0.35 * amount;
            p[6] = s;
            p[7] = s;
            p[8] = s;
            p[4] = k * 360.0;
        }
        Anim::Rise => {
            let k = (time / 1.2).min(1.0);
            p[1] = k * 1.4 * amount;
            p[0] = (time * tau * 1.5 + phase * tau).sin() * 0.12;
            let s = if k < 0.2 {
                k / 0.2
            } else {
                1.0 - (k - 0.2) / 0.8
            };
            p[6] = s;
            p[7] = s;
            p[8] = s;
        }
        Anim::Lunge => {
            // Forward is −Z for a creature facing the camera.
            let k = (time / 0.5).min(1.0);
            let push = (k * std::f32::consts::PI).sin();
            p[2] = -push * 0.7 * amount;
            p[1] = push * 0.12;
            p[3] = -push * 12.0;
        }
        Anim::Fall => {
            let k = (t / FALL_SECONDS).rem_euclid(1.0);
            p[1] = -k * FALL_METRES * amount;
        }
        Anim::Twinkle => {
            let s = 1.0 + (t * tau / 1.8).sin() * 0.2 * amount;
            p[6] = s;
            p[7] = s;
            p[8] = s;
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poses_are_finite_and_effects_end_at_rest() {
        for n in 0..18 {
            let a = Anim::from_u32(n);
            for i in 0..100 {
                assert!(
                    pose(a, 0.3, 1.0, i as f32 * 0.1)
                        .iter()
                        .all(|v| v.is_finite())
                );
            }
        }
        let close = |a: Pose, b: Pose| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3);
        assert!(close(pose(Anim::Shake, 0.0, 1.0, 2.0), REST));
        assert!(close(pose(Anim::Hop, 0.0, 1.0, 2.0), REST));
        // Rain falls all the way, then starts again from the top.
        assert!(pose(Anim::Fall, 0.0, 1.0, FALL_SECONDS * 0.99)[1] < -FALL_METRES * 0.95);
        assert!(pose(Anim::Fall, 0.0, 1.0, FALL_SECONDS * 1.01)[1] > -FALL_METRES * 0.05);
        assert_eq!(pose(Anim::Rise, 0.0, 1.0, 2.0)[6], 0.0, "hearts vanish");
        assert_eq!(
            pose(Anim::Wag, 0.2, -1.0, 0.4)[5],
            -pose(Anim::Wag, 0.2, 1.0, 0.4)[5]
        );
    }
}
