mod game;
mod video;

use bevy::{
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use game::*;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Gala 1984".into(),
                        resolution: (640, 768).into(),
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .init_resource::<Game>()
        .insert_resource(Time::<Fixed>::from_hz(60.))
        .add_systems(Startup, setup)
        .add_systems(PreUpdate, controls.after(bevy::input::InputSystems))
        .add_systems(FixedUpdate, play)
        .add_systems(Update, render)
        .run();
}

#[derive(Resource)]
struct Display(Handle<Image>);
#[derive(Resource)]
struct Tones([Handle<AudioSource>; 4]);

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    commands.spawn(Camera2d);
    let image = images.add(Image::new_fill(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        default(),
    ));
    commands.spawn((
        Sprite::from_image(image.clone()),
        Transform::from_scale(Vec3::splat(2.)),
    ));
    commands.insert_resource(Display(image));
    commands.insert_resource(Tones(
        [
            (960., 340., 80),
            (330., 70., 145),
            (440., 1320., 300),
            (160., 35., 450),
        ]
        .map(|(start, end, ms)| audio.add(chirp(start, end, ms))),
    ));
}

// Mono 16-bit PCM at 22050 Hz. Generate once so the executable needs no asset directory.
fn chirp(start: f32, end: f32, ms: u32) -> AudioSource {
    let samples = 22050 * ms / 1000;
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + samples * 2).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    for field in [16u32, 0x00010001, 22050, 44100, 0x00100002] {
        wav.extend(field.to_le_bytes());
    }
    wav.extend(b"data");
    wav.extend((samples * 2).to_le_bytes());
    let mut phase = 0.;
    for i in 0..samples {
        let t = i as f32 / samples as f32;
        phase += (start + (end - start) * t) / 22050.;
        let sample = if phase.fract() < 0.5 { 2500. } else { -2500. };
        wav.extend(((sample * (1. - t)) as i16).to_le_bytes());
    }
    AudioSource { bytes: wav.into() }
}

fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Game>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    if keys.just_pressed(Escape) {
        if game.screen == Screen::Menu {
            exit.write(AppExit::Success);
        } else {
            game.screen = Screen::Menu;
        }
        return;
    }
    let mode = game.mode;
    match game.screen {
        Screen::Menu => {
            if keys.just_pressed(Digit1) {
                game.start(Mode::Drift);
            } else if keys.just_pressed(Digit2) {
                game.start(Mode::Relay);
            } else if keys.just_pressed(Enter) {
                game.start(mode);
            } else if keys.any_just_pressed([ArrowDown, ArrowUp, KeyW, KeyS]) {
                game.mode = if mode == Mode::Drift {
                    Mode::Relay
                } else {
                    Mode::Drift
                };
            }
        }
        Screen::Playing if keys.just_pressed(KeyP) => game.screen = Screen::Paused,
        Screen::Paused if keys.just_pressed(KeyP) => game.screen = Screen::Playing,
        Screen::Over if keys.just_pressed(Enter) => game.start(mode),
        _ => (),
    }
}

fn play(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Game>,
    mut commands: Commands,
    tones: Res<Tones>,
) {
    use KeyCode::*;
    let direction =
        keys.any_pressed([ArrowRight, KeyD]) as i8 - keys.any_pressed([ArrowLeft, KeyA]) as i8;
    if let Some(sound) = game.step(direction as f32, keys.pressed(Space)) {
        commands.spawn((
            AudioPlayer::new(tones.0[sound as usize].clone()),
            PlaybackSettings::DESPAWN,
        ));
    }
}

fn render(
    game: Res<Game>,
    time: Res<Time>,
    display: Res<Display>,
    mut images: ResMut<Assets<Image>>,
) {
    let image = images.get_mut(&display.0).unwrap();
    video::Canvas(image.data.as_mut().unwrap()).draw(&game, time.elapsed_secs());
}

#[test]
fn bevy_decodes_synthesized_audio() {
    use bevy::audio::Decodable;
    let samples: Vec<_> = chirp(440., 1320., 300).decoder().collect();
    assert_eq!(samples.len(), 6615);
    assert!(samples.iter().any(|&s| s > 0));
    assert!(samples.iter().any(|&s| s < 0));
}
