use bevy::prelude::*;

pub const W: i32 = 320;
pub const H: i32 = 384;
pub const BASE: f32 = 350.;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Drift,
    Relay,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Drift => "STAR DRIFT",
            Self::Relay => "TWIN RELAY",
        }
    }
}

#[derive(Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Menu,
    Playing,
    Paused,
    Over,
}

pub struct Enemy {
    pub pos: Vec2,
    pub slot: usize,
    pub relay: bool,
    dive: Option<Dive>,
}

struct Dive {
    start: Vec2,
    target: f32,
    age: u32,
}

pub struct Shot {
    pub pos: Vec2,
    velocity: Vec2,
}

pub struct Burst {
    pub pos: Vec2,
    pub age: u32,
}

#[derive(Resource, Default)]
pub struct Game {
    pub screen: Screen,
    pub mode: Mode,
    pub score: u32,
    pub wave: u32,
    pub lives: u32,
    pub x: f32,
    pub shield: u32,
    pub twin: bool,
    pub enemies: Vec<Enemy>,
    pub lasers: Vec<Shot>,
    pub bombs: Vec<Shot>,
    pub bursts: Vec<Burst>,
    pub tick: u32,
    cooldown: u32,
}

#[derive(Clone, Copy)]
pub enum Sound {
    Fire,
    Hit,
    Link,
    Damage,
}

impl Game {
    pub fn start(&mut self, mode: Mode) {
        *self = Self {
            mode,
            screen: Screen::Playing,
            lives: 3,
            x: 160.,
            ..default()
        };
        self.next_wave();
    }

    fn next_wave(&mut self) {
        self.wave += 1;
        self.tick = 0;
        self.bombs.clear();
        self.lasers.clear();
        self.enemies = (0..40)
            .map(|slot| Enemy {
                pos: formation(self.mode, slot, 0.),
                slot,
                relay: self.mode == Mode::Relay && matches!(slot, 2 | 5),
                dive: None,
            })
            .collect();
    }

    // One simulation step is 1/60 second, independent of rendering speed.
    pub fn step(&mut self, direction: f32, fire: bool) -> Option<Sound> {
        if self.screen != Screen::Playing {
            return None;
        }
        self.tick += 1;
        self.shield = self.shield.saturating_sub(1);
        self.cooldown = self.cooldown.saturating_sub(1);
        self.bursts.retain_mut(|b| {
            b.age += 1;
            b.age < 18
        });
        let edge = if self.twin { 17. } else { 10. };
        self.x = (self.x + direction * 3.3).clamp(edge, W as f32 - edge);
        let mut sound = None;
        if fire && self.cooldown == 0 && (self.mode == Mode::Relay || self.lasers.is_empty()) {
            let offsets: &[f32] = if self.twin { &[-8., 8.] } else { &[0.] };
            for offset in offsets {
                self.lasers.push(Shot {
                    pos: vec2(self.x + offset, BASE - 9.),
                    velocity: vec2(0., -6.),
                });
            }
            self.cooldown = 11;
            sound = Some(Sound::Fire);
        }
        self.attack();
        for shot in self.lasers.iter_mut().chain(&mut self.bombs) {
            shot.pos += shot.velocity;
        }
        self.lasers.retain_mut(|laser| {
            if let Some(i) = self
                .enemies
                .iter()
                .position(|e| overlaps(laser.pos, e.pos, 8., 7.))
            {
                let e = self.enemies.remove(i);
                self.score += if e.dive.is_some() { 300 } else { 100 };
                self.bursts.push(Burst { pos: e.pos, age: 0 });
                if e.relay {
                    self.twin = true;
                    sound = Some(Sound::Link);
                } else {
                    sound = Some(Sound::Hit);
                }
                false
            } else {
                laser.pos.y > 22.
            }
        });
        let player = vec2(self.x, BASE);
        let width = if self.twin { 15. } else { 7. };
        let mut hit = false;
        self.bombs.retain(|b| {
            if overlaps(b.pos, player, width, 8.) {
                hit = true;
                return false;
            }
            b.pos.y < H as f32
        });
        if self.shield == 0
            && (hit
                || self
                    .enemies
                    .iter()
                    .any(|e| overlaps(e.pos, player, width + 5., 11.)))
        {
            self.bursts.push(Burst {
                pos: player,
                age: 0,
            });
            self.shield = 110;
            sound = Some(Sound::Damage);
            if self.twin {
                self.twin = false;
            } else {
                self.lives -= 1;
                if self.lives == 0 {
                    self.screen = Screen::Over;
                }
            }
        }
        if self.enemies.is_empty() && self.lives > 0 {
            self.next_wave();
        }
        sound
    }

    fn attack(&mut self) {
        let level = self.wave.min(12);
        let interval = 100 - level * 5;
        if self.tick.is_multiple_of(interval) {
            let first = (self.tick / interval * 17) as usize % self.enemies.len();
            let count = if self.mode == Mode::Relay { 2 } else { 1 };
            for n in 0..count {
                let i = (first + n * 5) % self.enemies.len();
                let e = &mut self.enemies[i];
                if e.dive.is_none() {
                    e.dive = Some(Dive {
                        start: e.pos,
                        target: self.x,
                        age: 0,
                    });
                }
            }
        }
        for e in &mut self.enemies {
            let home = formation(self.mode, e.slot, self.tick as f32 / 60.);
            if let Some(d) = &mut e.dive {
                d.age += 1;
                let t = d.age as f32 / (125 - level * 4) as f32;
                let side = if e.slot % 2 == 0 { 1. } else { -1. };
                let arc = side * 48. * (t * std::f32::consts::TAU).sin();
                e.pos = d.start.lerp(vec2(d.target, BASE), t);
                e.pos.x = (e.pos.x + arc).clamp(9., 311.);
                if e.pos.y > H as f32 + 8. {
                    e.dive = None;
                    e.pos = home;
                }
            } else {
                e.pos = home;
            }
        }
        let period = 62 - level * 3;
        if self.tick.is_multiple_of(period) {
            let i = (self.tick / period * 13) as usize % self.enemies.len();
            let pos = self.enemies[i].pos;
            if pos.y < BASE - 55. {
                let aim = (vec2(self.x, BASE) - pos).normalize();
                self.bombs.push(Shot {
                    pos,
                    velocity: aim * (2. + level as f32 * 0.12),
                });
            }
        }
    }
}

fn overlaps(a: Vec2, b: Vec2, w: f32, h: f32) -> bool {
    (a.x - b.x).abs() <= w && (a.y - b.y).abs() <= h
}

fn formation(mode: Mode, slot: usize, t: f32) -> Vec2 {
    let row = (slot / 8) as f32;
    let col = (slot % 8) as f32 - 3.5;
    match mode {
        Mode::Drift => vec2(160. + col * 30. + 38. * (t * 1.5).sin(), 65. + row * 22.),
        Mode::Relay => vec2(
            160. + col * (30. + 5. * (t * 2.).sin()),
            55. + row * 23. + col.abs() * 9. + 9. * (t * 2.).cos(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_have_distinct_fire_and_dive_patterns() {
        for (mode, shots, divers) in [(Mode::Drift, 1, 1), (Mode::Relay, 2, 2)] {
            let mut g = Game::default();
            g.start(mode);
            for _ in 0..12 {
                g.step(0., true);
            }
            assert_eq!(g.lasers.len(), shots);
            for _ in 12..96 {
                g.step(0., false);
            }
            assert_eq!(
                g.enemies.iter().filter(|e| e.dive.is_some()).count(),
                divers
            );
        }
    }

    #[test]
    fn last_gold_target_grants_twin_fire_into_next_wave() {
        let mut g = Game::default();
        g.start(Mode::Relay);
        g.enemies.retain(|e| e.slot == 2);
        g.lasers.push(Shot {
            pos: vec2(115., 84.),
            velocity: vec2(0., -6.),
        });
        g.step(0., false);
        assert_eq!((g.wave, g.score, g.enemies.len()), (2, 100, 40));
        g.step(0., true);
        assert_eq!(
            g.lasers.iter().map(|s| s.pos.x).collect::<Vec<_>>(),
            [152., 168.]
        );
        g.bombs.push(Shot {
            pos: vec2(168., BASE),
            velocity: Vec2::ZERO,
        });
        g.step(0., false);
        assert!(!g.twin);
        assert_eq!(g.lives, 3);
    }

    #[test]
    fn pause_and_game_over_freeze_the_simulation() {
        let mut g = Game::default();
        g.start(Mode::Drift);
        g.screen = Screen::Paused;
        g.step(1., true);
        assert_eq!((g.tick, g.x, g.lasers.len()), (0, 160., 0));
        g.screen = Screen::Playing;
        for _ in 0..1800 {
            g.step(0., false);
        }
        assert!(g.screen == Screen::Over);
        let tick = g.tick;
        g.step(-1., true);
        assert_eq!(g.tick, tick);
        g.start(Mode::Drift);
        assert_eq!((g.lives, g.tick, g.wave), (3, 0, 1));
    }
}
