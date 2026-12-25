use crate::game::*;
use font8x8::{BASIC_FONTS, UnicodeFonts};

const NIGHT: u32 = 0x06071b;
const WHITE: u32 = 0xfffaff;
const CYAN: u32 = 0x45f6ff;
const GOLD: u32 = 0xffd854;
const PINK: u32 = 0xff518c;
const LILAC: u32 = 0xaca6de;
const SHIP: &[&str] = &[
    "......w......",
    ".....www.....",
    ".....wcw.....",
    ".....cbc.....",
    ".c..wcbcw..c.",
    ".c.wwcccww.c.",
    ".cwbbwwwbbwc.",
    "ccwwwwwwwwwcc",
    "cbwwbcccbwwbc",
    "b..p.bbb.p..b",
    "...y.....y...",
];
const FOES: [&[&str]; 3] = [
    &[
        "c....w....c",
        "cc..ccc..cc",
        ".ccwwwwwcc.",
        "..ccbbbcc..",
        ".ccwbbbwcc.",
        "ccc..c..ccc",
        "c...ccc...c",
    ],
    &[
        "...c...c...",
        "..ccwwwcc..",
        ".ccwwcwwcc.",
        "ccbbbbbbbcc",
        "c.cwbbbwc.c",
        "..ccccccc..",
        ".cc.....cc.",
    ],
    &[
        "....www....",
        ".c.wcccw.c.",
        "cccccwccccc",
        ".ccbbbbbcc.",
        "..cwcccwc..",
        ".cc.c.c.cc.",
        "c...c.c...c",
    ],
];

pub struct Canvas<'a>(pub &'a mut [u8]);

impl Canvas<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let rgba = ((color << 8) | 255).to_be_bytes();
        for row in y.max(0)..(y + h).min(H) {
            for col in x.max(0)..(x + w).min(W) {
                let i = (row * W + col) as usize * 4;
                self.0[i..i + 4].copy_from_slice(&rgba);
            }
        }
    }

    fn text(&mut self, x: i32, y: i32, s: &str, size: i32, color: u32) {
        for (i, ch) in s.chars().enumerate() {
            for (j, bits) in BASIC_FONTS.get(ch).unwrap().iter().enumerate() {
                for k in 0..8 {
                    if bits & (1 << k) != 0 {
                        self.rect(
                            x + (i as i32 * 8 + k) * size,
                            y + j as i32 * size,
                            size,
                            size,
                            color,
                        );
                    }
                }
            }
        }
    }

    fn center(&mut self, y: i32, s: &str, size: i32, color: u32) {
        self.text(160 - s.len() as i32 * 4 * size, y, s, size, color);
    }

    fn sprite(&mut self, x: i32, y: i32, rows: &[&str], size: i32, color: u32) {
        for (j, row) in rows.iter().enumerate() {
            for (i, pixel) in row.bytes().enumerate() {
                let ink = match pixel {
                    b'w' => WHITE,
                    b'b' => 0x473e97,
                    b'p' => PINK,
                    b'y' => GOLD,
                    b'c' => color,
                    _ => continue,
                };
                self.rect(
                    x + (i as i32 - row.len() as i32 / 2) * size,
                    y + (j as i32 - rows.len() as i32 / 2) * size,
                    size,
                    size,
                    ink,
                );
            }
        }
    }

    pub fn draw(&mut self, g: &Game, seconds: f32) {
        self.rect(0, 0, W, H, NIGHT);
        let time = if g.screen == Screen::Menu {
            seconds
        } else {
            g.tick as f32 / 60.
        };
        for n in 1..225 {
            let x = (n * 239 + n * n * 31) % W;
            let y = (n * 127 + n * n * 7 + (time * (8 + n % 4 * 9) as f32) as i32) % H;
            let color = [0x4b599b, 0x415087, 0x674f87, 0x2c3059, LILAC][n as usize % 5];
            if n % 39 == 0 {
                self.rect(x - 2, y, 5, 1, color);
                self.rect(x, y - 2, 1, 5, color);
            }
            self.rect(x, y, 1, 1, color);
        }
        if g.screen == Screen::Menu {
            self.menu(g.mode);
        } else {
            self.field(g);
        }
    }

    fn menu(&mut self, mode: Mode) {
        for y in 0..44 {
            let r = 12 + y * 3;
            self.rect(160 - r, 107 + y, 2 * r, 1, 0x271452);
            if y % 7 < 2 {
                self.rect(160 - r, 107 + y, 2 * r, 1, 0x6734a1);
            }
        }
        for x in 0..W {
            let y = 123 + (x - 160).abs() / 6 + ((x * 19) % 11) / 3;
            self.rect(x, y, 1, 156 - y, NIGHT);
            self.rect(x, y, 1, 2, 0xae55ec);
        }
        self.center(16, "*  O R B I T A L   A R C A D E  *", 1, LILAC);
        for (word, top, scale, palette) in [
            (
                "GALA",
                37,
                7,
                [
                    WHITE, 0xcaffff, CYAN, 0x30caff, 0x5689ff, 0x8375ff, 0xb394ff,
                ],
            ),
            (
                "1984",
                94,
                5,
                [WHITE, 0xffef88, GOLD, 0xffa342, 0xff805a, PINK, 0xff3582],
            ),
        ] {
            for shadow in [true, false] {
                for (i, ch) in word.chars().enumerate() {
                    for (j, bits) in BASIC_FONTS.get(ch).unwrap()[..7].iter().enumerate() {
                        for k in 0..8 {
                            if bits & (1 << k) == 0 {
                                continue;
                            }
                            for dy in 0..scale {
                                let y = j as i32 * scale + dy;
                                let x = 160 + (i as i32 * 8 + k - 16) * scale + (7 * scale - y) / 4;
                                if shadow {
                                    self.rect(x - 2, top + y - 2, scale + 4, 8, 0x33186f);
                                } else {
                                    self.rect(x, top + y, scale, 1, palette[j]);
                                }
                            }
                        }
                    }
                }
            }
        }
        self.center(155, "SELECT GAME", 1, WHITE);
        for x in [42, 212] {
            self.rect(x, 158, 66, 1, 0x494578);
        }
        for (choice, y, color, hint) in [
            (Mode::Drift, 179, CYAN, "Single shot / solo dives"),
            (Mode::Relay, 246, GOLD, "Hit gold for twin fire"),
        ] {
            let active = choice == mode;
            self.rect(25, y, 270, 56, if active { color } else { 0x454271 });
            self.rect(26, y + 1, 268, 54, if active { 0x171940 } else { 0x0e0e29 });
            if active {
                self.rect(25, y, 4, 56, color);
                self.text(10, y + 25, ">", 1, color);
            }
            if choice == Mode::Drift {
                self.sprite(54, y + 26, SHIP, 2, color);
            } else {
                for x in [46, 63] {
                    self.sprite(x, y + 27, SHIP, 1, color);
                }
            }
            self.text(
                82,
                y + 11,
                choice.name(),
                2,
                if active { color } else { WHITE },
            );
            self.text(82, y + 35, hint, 1, LILAC);
            self.text(
                265,
                y + 13,
                if choice == Mode::Drift { "01" } else { "02" },
                1,
                color,
            );
        }
        self.center(324, "UP/DOWN  SELECT    ENTER  START", 1, WHITE);
        self.center(356, "A/D MOVE   SPACE FIRE   P PAUSE", 1, LILAC);
    }

    fn field(&mut self, g: &Game) {
        self.rect(0, 0, W, 27, NIGHT);
        self.text(9, 10, &format!("{:07}", g.score), 1, GOLD);
        self.center(10, g.mode.name(), 1, CYAN);
        self.text(247, 10, &format!("WAVE {:02}", g.wave), 1, WHITE);
        self.rect(8, 25, 304, 1, 0x393269);
        for e in &g.enemies {
            let row = e.slot / 8;
            let color = if e.relay {
                GOLD
            } else {
                [PINK, 0xff855a, 0xbc77ff, CYAN, 0x55ffab][row]
            };
            let (x, y) = (e.pos.x as i32, e.pos.y as i32);
            if e.relay {
                self.text(x - 4, y - 14, "+", 1, GOLD);
            }
            self.sprite(x, y, FOES[row % 3], 1, color);
        }
        for laser in &g.lasers {
            self.rect(laser.pos.x as i32, laser.pos.y as i32 - 3, 2, 7, CYAN);
        }
        for bomb in &g.bombs {
            let (x, y) = (bomb.pos.x as i32, bomb.pos.y as i32);
            self.rect(x - 1, y - 3, 3, 7, PINK);
            self.rect(x, y - 1, 1, 4, GOLD);
        }
        for b in &g.bursts {
            for i in 0..12 {
                let angle = i as f32 * std::f32::consts::TAU / 12.;
                let r = b.age as f32 + 3.;
                self.rect(
                    (b.pos.x + angle.cos() * r) as i32,
                    (b.pos.y + angle.sin() * r) as i32,
                    2,
                    2,
                    [GOLD, PINK, WHITE][i % 3],
                );
            }
        }
        if g.lives > 0 && g.shield % 12 < 8 {
            if g.twin {
                for dx in [-8, 8] {
                    self.sprite(g.x as i32 + dx, BASE as i32, SHIP, 1, GOLD);
                }
            } else {
                self.sprite(g.x as i32, BASE as i32, SHIP, 1, CYAN);
            }
        }
        for i in 0..g.lives {
            self.sprite(16 + i as i32 * 18, 373, SHIP, 1, CYAN);
        }
        self.text(246, 370, "ESC MENU", 1, LILAC);
        if g.screen == Screen::Playing {
            if g.tick < 80 {
                self.center(232, &format!("WAVE {:02}", g.wave), 2, WHITE);
            }
        } else {
            let (title, hint) = if g.screen == Screen::Paused {
                ("PAUSED", "P RESUME")
            } else {
                ("GAME OVER", "ENTER RETRY")
            };
            self.rect(45, 167, 230, 63, PINK);
            self.rect(46, 168, 228, 61, NIGHT);
            self.center(180, title, 2, WHITE);
            self.center(210, hint, 1, CYAN);
        }
    }
}
