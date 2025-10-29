use bevy::{
    audio::PlaybackSettings,
    color::palettes::css::{BLACK, DARK_GREEN, WHITE_SMOKE},
    prelude::*,
};
use rand::Rng;
use std::env;
use std::path::PathBuf;

#[derive(Component)]
struct Sun;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct WinHand;

#[derive(Component)]
struct FadeScreen;

#[derive(Resource, Default)]
struct Game {
    timer: f32,
    minutes: i32,
    seconds: i32,
    timer_spawned: bool,
}

#[derive(Resource, Default)]
struct TutorialText {
    timer: f32,
    displayed: bool,
}

#[derive(Component)]
struct TutorialTextEntity;

#[derive(Component)]
struct GameTimerText;

#[derive(Resource, Default)]
struct HoldTimer {
    duration: f32,
}

#[derive(Resource, Default)]
struct GameState {
    won: bool,
}

#[derive(Resource, Default)]
struct WinSequence {
    state: u8,
    timer: f32,
    active: bool,
    spawned: bool,
}

#[derive(Component)]
struct Flower {
    frames: Vec<Handle<Image>>,
    current_index: usize,
    timer: Timer,
}

#[derive(Component)]
struct VignetteTop;

#[derive(Component)]
struct VignetteBot;

#[derive(Component)]
struct Cloud;

#[derive(Component)]
struct AnimationComponent {
    frames: Vec<Handle<Image>>,
    frame_durations: Vec<f32>,
    current_index: usize,
    timer: Timer,
}

#[derive(Resource)]
struct CloudAssets {
    frames: Vec<Handle<Image>>,
}

#[derive(Resource, PartialEq)]
enum CurrentAudio {
    Ambience,
    Music,
}

const SPEED_M_FLOAT: f32 = 1.0;
const SPEED_M_INT: i32 = SPEED_M_FLOAT as i32;
const SCALE_DECAY: f32 = 0.9999312825;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Touch Grass (Rust ) | Press and Hold \"E\"".into(),
            resolution: (1200, 800).into(),
            resizable: false,
            ..default()
        }),
        ..default()
    }))
    .insert_resource(CurrentAudio::Ambience)
    .insert_resource(GameState::default())
    .insert_resource(Game::default())
    .insert_resource(TutorialText::default())
    .init_resource::<HoldTimer>()
    .insert_resource(WinSequence::default())
    .add_systems(Startup, (setup, spawn_flowers))
    .add_systems(
        Update,
        (
            bg_sound_toggle,
            inhale_exhale,
            animate_entities,
            animate_clouds,
            hand_movement,
            start_win_sequence,
            game_timer,
            tutorial_text_system,
            animate_flowers,
            win_sequence_system.run_if(|game_state: Res<GameState>| game_state.won),
        ),
    )
    .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // spawn 2d camera
    commands.spawn(Camera2d::default());

    // intialize background sound
    let nature = asset_server.load(asset_path("sounds/nature_ambience.ogg"));
    commands.spawn((
        AudioPlayer::new(nature),
        PlaybackSettings {
            volume: bevy::audio::Volume::Linear(0.15),
            ..default()
        },
    ));

    // spawn black screen sprite
    commands.spawn((
        Sprite {
            color: Color::srgba(0.0, 0.0, 0.0, 0.0),
            custom_size: Some(Vec2::new(1200.0, 800.0)),
            ..default()
        },
        Transform {
            translation: Vec3::new(0.0, 0.0, 10.0),
            ..default()
        },
        FadeScreen,
        Visibility::Hidden,
    ));
    // load images

    let hand_frames = vec![
        asset_server.load(asset_path("hands/hand0.png")),
        asset_server.load(asset_path("hands/hand1.png")),
        asset_server.load(asset_path("hands/hand2.png")),
        asset_server.load(asset_path("hands/hand1.png")),
    ];
    let hand_durations = vec![2.0, 0.25, 0.25, 0.25];

    // spawn sky
    let sky = asset_server.load(asset_path("background/sky.png"));

    commands.spawn((
        Sprite::from_image(sky.clone()),
        Transform {
            translation: Vec3::new(0.0, 0.0, 0.0),
            ..default()
        },
        GlobalTransform::default(),
    ));

    // sun
    let sun_frames: Vec<Handle<Image>> = (0..=11)
        .map(|i| asset_server.load(asset_path(format!("background/sun/sun{i}.png").as_str())))
        .collect();
    let sun_durations = vec![
        0.45, 0.45, 0.45, 0.45, 0.45, 0.45, 0.45, 0.45, 0.45, 0.45, 0.45, 0.45,
    ];
    commands.spawn((
        Sprite::from_image(sun_frames[0].clone()),
        AnimationComponent {
            frames: sun_frames.clone(),
            frame_durations: sun_durations.clone(),
            current_index: 0,
            timer: Timer::from_seconds(sun_durations[0], TimerMode::Once),
        },
        Transform {
            translation: Vec3::new(-400.0, 200.0, 0.1),
            ..default()
        },
        GlobalTransform::default(),
        Sun,
    ));

    // clouds
    let clouds_frames: Vec<Handle<Image>> = (0..=1)
        .map(|i| asset_server.load(asset_path(format!("background/clouds{i}.png").as_str())))
        .collect();

    commands.insert_resource(CloudAssets {
        frames: clouds_frames.clone(),
    });

    commands.spawn((
        Sprite::from_image(clouds_frames[0].clone()),
        Transform {
            translation: Vec3::new(0.0, 0.0, 0.2),
            ..default()
        },
        Cloud,
    ));

    commands.spawn((
        Sprite::from_image(clouds_frames[1].clone()),
        Transform {
            translation: Vec3::new(-2400.0, 0.0, 0.2),
            ..default()
        },
        Cloud,
    ));

    // load ground
    commands.spawn((
        Sprite::from_image(
            asset_server
                .load(asset_path("background/ground.png"))
                .clone(),
        ),
        Transform {
            translation: Vec3::new(0.0, 0.0, 0.3),
            ..default()
        },
    ));

    //load grass
    let grass_frames: Vec<Handle<Image>> = (0..=11)
        .map(|i| asset_server.load(asset_path(format!("sprites/grass{i}.png").as_str())))
        .collect();
    let grass_durations = vec![
        0.35, 0.35, 0.35, 0.35, 0.35, 0.35, 0.35, 0.35, 0.35, 0.35, 0.35, 0.35,
    ];

    commands.spawn((
        Sprite::from_image(grass_frames[0].clone()),
        AnimationComponent {
            frames: grass_frames.clone(),
            frame_durations: grass_durations.clone(),
            current_index: 0,
            timer: Timer::from_seconds(grass_durations[0], TimerMode::Once),
        },
        Transform {
            translation: Vec3::new(0.0, -125.0, 0.4),
            ..default()
        },
    ));

    // spawn hands

    commands.spawn((
        Sprite::from_image(hand_frames[0].clone()),
        AnimationComponent {
            frames: hand_frames.clone(),
            frame_durations: hand_durations.clone(),
            current_index: 0,
            timer: Timer::from_seconds(hand_durations[0], TimerMode::Once),
        },
        Transform {
            translation: Vec3::new(-525.0, -750.0, 0.5),
            scale: Vec3::splat(0.50),
            ..default()
        },
        GlobalTransform::default(),
        Player,
    ));

    //load vignette
    let vignette_top = asset_server.load(asset_path("sprites/vignette_top.png"));
    let vignette_bot = asset_server.load(asset_path("sprites/vignette_bot.png"));

    commands.spawn((
        Sprite::from_image(vignette_top.clone()),
        Transform {
            translation: Vec3::new(0.0, 225.0, 0.6),
            scale: Vec3::splat(0.5),
            ..default()
        },
        GlobalTransform::default(),
        VignetteTop,
    ));

    commands.spawn((
        Sprite::from_image(vignette_bot.clone()),
        Transform {
            translation: Vec3::new(0.0, -225.0, 0.6),
            scale: Vec3::splat(0.5),
            ..default()
        },
        GlobalTransform::default(),
        VignetteBot,
    ));

    // preload win_hand asset
    let win_hand = asset_server.load(asset_path("hands/end_hand.png"));

    commands.spawn((
        Sprite::from_image(win_hand.clone()),
        Transform {
            translation: Vec3::new(-75.0, -291.0, 0.6),
            scale: Vec3::splat(0.11517015),
            ..default()
        },
        GlobalTransform::default(),
        Visibility::Hidden,
        WinHand,
    ));
}

fn animate_entities(time: Res<Time>, mut query: Query<(&mut Sprite, &mut AnimationComponent)>) {
    for (mut sprite, mut anim) in &mut query {
        anim.timer.tick(time.delta());

        if anim.timer.just_finished() {
            anim.current_index = (anim.current_index + 1) % anim.frames.len();
            let next_duration = anim.frame_durations[anim.current_index];
            anim.timer
                .set_duration(std::time::Duration::from_secs_f32(next_duration));
            anim.timer.reset();

            sprite.image = anim.frames[anim.current_index].clone();
        }
    }
}

fn animate_clouds(
    time: Res<Time>,
    cloud_assets: Res<CloudAssets>,
    mut clouds_query: Query<(&mut Transform, &mut Sprite), With<Cloud>>,
) {
    let dt = time.delta_secs();
    for (mut transform, mut sprite) in &mut clouds_query {
        transform.translation.x += 10.0 * dt; // default 10

        if transform.translation.x > 1800.0 {
            transform.translation.x = -3000.0;

            if sprite.image == cloud_assets.frames[0] {
                sprite.image = cloud_assets.frames[1].clone();
            } else {
                sprite.image = cloud_assets.frames[0].clone();
            }
        }
    }
}

fn hand_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut hand_query: Query<
        &mut Transform,
        (With<Player>, Without<VignetteTop>, Without<VignetteBot>),
    >,
    mut vignette_top_query: Query<
        &mut Transform,
        (With<VignetteTop>, Without<Player>, Without<VignetteBot>),
    >,
    mut vignette_bot_query: Query<
        &mut Transform,
        (With<VignetteBot>, Without<Player>, Without<VignetteTop>),
    >,
    mut hold_timer: ResMut<HoldTimer>,
    mut game_state: ResMut<GameState>,
    sequence: ResMut<WinSequence>,
) {
    let dt = time.delta_secs();

    if keyboard.pressed(KeyCode::KeyE) && !sequence.active {
        if !game_state.won {
            hold_timer.duration += dt * 0.005 * SPEED_M_FLOAT;
            let intensity = (hold_timer.duration * 1.2).min(1.0);
            let target_position = Vec3::new(-62.0, 0.0, 0.5);
            for mut transform in &mut hand_query {
                // Movement logic
                if transform.translation.x >= target_position.x && !game_state.won {
                    // println!(
                    //     "Done | Coords x:{} y:{} Scale {:?}",
                    //     transform.translation.x.round(),
                    //     transform.translation.y.round(),
                    //     transform.scale.x
                    // );
                    game_state.won = true;
                } else {
                    // println!(
                    //     "Coords x:{} y:{} Scale {:?}",
                    //     transform.translation.x.round(),
                    //     transform.translation.y.round(),
                    //     transform.scale.x
                    // );
                    if !game_state.won {
                        transform.scale *= SCALE_DECAY.powi(SPEED_M_INT);
                        transform.translation += Vec3::new(
                            3.1185 * SPEED_M_FLOAT * dt,
                            3.21779 * SPEED_M_FLOAT * dt,
                            0.0,
                        );
                        let mut rng = rand::thread_rng();

                        let rotation_strength = 0.02 * intensity;
                        let rotation_noise: f32 = (rng.r#gen::<f32>() - 0.5) * rotation_strength;
                        transform.rotation = Quat::from_rotation_z(rotation_noise);

                        let jitter_strength = 0.75 * intensity;
                        let jitter_x = (rng.r#gen::<f32>() - 0.5) * jitter_strength;
                        let jitter_y = (rng.r#gen::<f32>() - 0.5) * jitter_strength;
                        transform.translation += Vec3::new(
                            jitter_x * SPEED_M_FLOAT * 0.01,
                            jitter_y * SPEED_M_FLOAT * 0.01,
                            0.0,
                        );

                        for mut transform in &mut vignette_top_query {
                            if transform.translation.y >= 0.0 {
                                // println!("vig_top_y:{}", transform.translation.y.round(),);
                                transform.translation.y -= 1.25 * SPEED_M_FLOAT * time.delta_secs();
                            }
                        }
                        for mut transform in &mut vignette_bot_query {
                            if transform.translation.y <= 0.0 {
                                // println!("vig_bot_y:{}", transform.translation.y.round(),);
                                transform.translation.y += 1.25 * SPEED_M_FLOAT * time.delta_secs();
                            }
                        }
                    }
                }
            }
        }
    } else if keyboard.just_released(KeyCode::KeyE) && game_state.won && !sequence.active {
        println!("You touched grass!");
    } else if keyboard.just_released(KeyCode::KeyE) {
        if !game_state.won {
            hold_timer.duration = 0.0;
            // f == debug ; e == finished
            for mut transform in &mut hand_query {
                transform.scale = Vec3::splat(0.50);
                transform.translation = Vec3::new(-525.0, -750.0, 0.5);
            }
            for mut transform in &mut vignette_top_query {
                transform.translation = Vec3::new(0.0, 225.0, 0.6);
            }
            for mut transform in &mut vignette_bot_query {
                transform.translation = Vec3::new(0.0, -225.0, 0.6);
            }
        }
    }
}

fn bg_sound_toggle(
    keyboard: Res<ButtonInput<KeyCode>>,
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    mut current_audio: ResMut<CurrentAudio>,
    query: Query<Entity, With<AudioPlayer>>,
    game_state: Res<GameState>,
    sequence: ResMut<WinSequence>,
) {
    if sequence.active {
        return;
    }
    if keyboard.pressed(KeyCode::KeyE)
        && *current_audio == CurrentAudio::Ambience
        && !game_state.won
        && !sequence.active
    {
        if !sequence.active {
            for e in &query {
                commands.entity(e).despawn();
            }
            let music = asset_server.load(asset_path("sounds/subtle_betrayal.ogg"));
            commands.spawn((
                AudioPlayer::new(music),
                PlaybackSettings {
                    volume: bevy::audio::Volume::Linear(0.15),
                    ..default()
                },
            ));
            *current_audio = CurrentAudio::Music;
        }
    }
    if keyboard.just_released(KeyCode::KeyE)
        && *current_audio == CurrentAudio::Music
        && !game_state.won
        && !sequence.active
    {
        if !sequence.active {
            for e in &query {
                commands.entity(e).despawn();
            }
            let nature = asset_server.load(asset_path("sounds/nature_ambience.ogg"));
            commands.spawn((
                AudioPlayer::new(nature),
                PlaybackSettings {
                    volume: bevy::audio::Volume::Linear(0.15),
                    ..default()
                },
            ));
            *current_audio = CurrentAudio::Ambience;
        }
    }
}

fn inhale_exhale(
    keyboard: Res<ButtonInput<KeyCode>>,
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    game_state: ResMut<GameState>,
    sequence: ResMut<WinSequence>,
) {
    if sequence.active {
        return;
    }
    if keyboard.just_pressed(KeyCode::KeyE) && !game_state.won && !sequence.active {
        let inhale = asset_server.load(asset_path("sounds/inhale.ogg"));
        commands.spawn((
            AudioPlayer::new(inhale),
            PlaybackSettings {
                volume: bevy::audio::Volume::Linear(0.15),
                ..default()
            },
        ));
    }

    if keyboard.just_released(KeyCode::KeyE) && !game_state.won && !sequence.active {
        let exhale = asset_server.load(asset_path("sounds/exhale.ogg"));
        commands.spawn((
            AudioPlayer::new(exhale),
            PlaybackSettings {
                volume: bevy::audio::Volume::Linear(0.15),
                ..default()
            },
        ));
    }
}

fn win_sequence_system(
    time: Res<Time>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut queries: ParamSet<(
        Query<(&mut Sprite, &mut Visibility), With<FadeScreen>>,
        Query<&mut Visibility, With<WinHand>>,
    )>,
    hand_query: Query<Entity, With<Player>>,
    grass_query: Query<Entity, With<AnimationComponent>>,
    vignette_top_query: Query<Entity, With<VignetteTop>>,
    vignette_bot_query: Query<Entity, With<VignetteBot>>,
    audio_query: Query<Entity, With<AudioPlayer>>,
    mut sequence: ResMut<WinSequence>,
) {
    let dt = time.delta_secs();

    match sequence.state {
        1 => {
            for e in &audio_query {
                commands.entity(e).despawn();
            }
            let mut fade_query = queries.p0();
            if let Ok((mut fade_sprite, mut fade_vis)) = fade_query.single_mut() {
                *fade_vis = Visibility::Visible;
                let mut linear_color = LinearRgba::from(fade_sprite.color);
                linear_color.alpha = (linear_color.alpha + dt / 2.0).min(1.0);
                fade_sprite.color = Color::from(linear_color);

                if linear_color.alpha >= 1.0 {
                    sequence.state = 2;
                    sequence.timer = 0.0;
                    sequence.spawned = false;
                }
            }
        }
        2 => {
            if !sequence.spawned {
                let rip_grass = asset_server.load(asset_path("sounds/rip_grass.ogg"));
                commands.spawn((
                    AudioPlayer::new(rip_grass),
                    PlaybackSettings {
                        volume: bevy::audio::Volume::Linear(0.15),
                        ..default()
                    },
                ));
                sequence.spawned = true;
            }

            sequence.timer += dt;
            if sequence.timer >= 2.0 {
                for e in &hand_query {
                    commands.entity(e).despawn();
                }
                for e in &grass_query {
                    commands.entity(e).despawn();
                }
                for e in &vignette_top_query {
                    commands.entity(e).despawn();
                }
                for e in &vignette_bot_query {
                    commands.entity(e).despawn();
                }

                sequence.state = 3;
                sequence.spawned = false;
            }
        }
        3 => {
            let mut win_hand_query = queries.p1();
            for mut visibility in &mut win_hand_query {
                *visibility = Visibility::Visible;
            }
            sequence.state = 4;
        }
        4 => {
            let mut fade_query = queries.p0();
            if let Ok((mut fade_sprite, _)) = fade_query.single_mut() {
                let mut linear_color = LinearRgba::from(fade_sprite.color);
                linear_color.alpha = (linear_color.alpha - dt / 2.0).max(0.0);
                fade_sprite.color = Color::from(linear_color);

                if linear_color.alpha <= 0.0 {
                    commands.spawn((
                        Text::new("You Touched Grass!"),
                        TextFont {
                            font_size: 69.0,
                            ..default()
                        },
                        TextColor(DARK_GREEN.into()),
                        TextShadow { ..default() },
                        TextLayout::new_with_justify(Justify::Center),
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(400),
                            left: px(225),
                            ..default()
                        },
                    ));
                    sequence.state = 5;
                    sequence.spawned = false;
                }
            }
        }
        5 => {
            if !sequence.spawned {
                let choir = asset_server.load(asset_path("sounds/heaven_choir.ogg"));
                commands.spawn((
                    AudioPlayer::new(choir),
                    PlaybackSettings {
                        volume: bevy::audio::Volume::Linear(0.15),
                        ..default()
                    },
                ));
                sequence.spawned = true;
                sequence.timer = 0.0;
            }

            sequence.timer += dt;
            if sequence.timer >= 17.5 {
                println!(
                    "\n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \n \nYou touched grass!"
                );
                std::process::exit(0);
            }
        }
        _ => {}
    }
}

fn start_win_sequence(mut sequence: ResMut<WinSequence>, game_state: Res<GameState>) {
    if game_state.won && !sequence.active {
        sequence.active = true;
        sequence.state = 1;
    }
}

fn game_timer(
    mut game: ResMut<Game>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    sequence: ResMut<WinSequence>,
    time: Res<Time>,
    mut text_query: Query<(&mut Text, &mut Visibility), With<GameTimerText>>,
    game_state: Res<GameState>,
) {
    let dt = time.delta_secs();

    if keyboard.pressed(KeyCode::KeyE) && !game_state.won && !sequence.active {
        game.timer += dt;
    }
    game.minutes = (game.timer / 60.0).floor() as i32;
    game.seconds = (game.timer % 60.0).floor() as i32;

    if !game.timer_spawned {
        commands.spawn((
            Text::new(format!("{}:{:02}", game.minutes, game.seconds)),
            Transform {
                translation: Vec3::new(0.0, 0.0, 5.0),
                ..default()
            },
            TextFont {
                font_size: 24.0,
                ..default()
            },
            TextColor(DARK_GREEN.into()),
            TextBackgroundColor(BLACK.into()),
            TextLayout::new_with_justify(Justify::Center),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(750),
                left: px(1100),
                ..default()
            },
            Visibility::Visible,
            GameTimerText,
        ));
        game.timer_spawned = true;
        return;
    }
    if let Ok((mut text, mut visibility)) = text_query.single_mut() {
        text.0 = format!("{}:{:02}", game.minutes, game.seconds);

        if game_state.won && sequence.active {
            *visibility = Visibility::Hidden;
        } else {
            *visibility = Visibility::Visible;
        }
    }
}

fn tutorial_text_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut tutorial: ResMut<TutorialText>,
    hand_query: Query<&Transform, With<Player>>,
    mut commands: Commands,
    time: Res<Time>,
    sequence: ResMut<WinSequence>,
    tutorial_query: Query<Entity, With<TutorialTextEntity>>,
) {
    let dt = time.delta_secs();

    let hand_moved = hand_query
        .iter()
        .any(|t| t.translation != Vec3::new(-525.0, -750.0, 0.5));

    if !keyboard.pressed(KeyCode::KeyE) && !hand_moved {
        tutorial.timer += dt;
    }

    if tutorial.timer >= 6.9 && !tutorial.displayed && !sequence.active {
        commands.spawn((
            Text::new("Press and Hold \"E\" to Touch Grass!"),
            Transform {
                translation: Vec3::new(0.0, 0.0, 5.0),
                ..default()
            },
            TextFont {
                font_size: 32.0,
                ..default()
            },
            TextColor(WHITE_SMOKE.into()),
            TextBackgroundColor(BLACK.into()),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(450),
                left: px(275),
                ..default()
            },
            TutorialTextEntity,
        ));
        tutorial.displayed = true;
    }

    if keyboard.pressed(KeyCode::KeyE) && tutorial.displayed {
        for entity in &tutorial_query {
            commands.entity(entity).despawn();
        }
        tutorial.displayed = false;
        tutorial.timer = 0.0;
    }
}

fn spawn_flowers(mut commands: Commands, asset_server: Res<AssetServer>) {
    let positions = vec![
        Vec3::new(-569.0, -250.0, 0.4),
        Vec3::new(-605.0, -150.0, 0.4),
        Vec3::new(-442.0, -397.0, 0.4),
        Vec3::new(-400.0, -300.0, 0.4),
        Vec3::new(-314.0, -375.0, 0.4),
        Vec3::new(-220.0, -210.0, 0.4),
        Vec3::new(-10.0, -260.0, 0.4),
        Vec3::new(142.0, -397.0, 0.4),
        Vec3::new(169.0, -183.0, 0.4),
        Vec3::new(369.0, -375.0, 0.4),
        Vec3::new(444.0, -275.0, 0.4),
        Vec3::new(524.0, -215.0, 0.4),
        Vec3::new(554.0, -135.0, 0.4),
        Vec3::new(600.0, -375.0, 0.4),
    ];
    let frames: Vec<Handle<Image>> = (0..=1)
        .map(|i| asset_server.load(asset_path(format!("sprites/flower{i}.png").as_str())))
        .collect();

    let mut rng = rand::thread_rng();
    for pos in positions {
        let duration = rng.gen_range(0.35..3.5);

        commands.spawn((
            Sprite::from_image(frames[0].clone()),
            Flower {
                frames: frames.clone(),
                current_index: 0,
                timer: Timer::from_seconds(duration, TimerMode::Once),
            },
            Transform {
                translation: pos,
                ..default()
            },
        ));
    }
}

fn animate_flowers(time: Res<Time>, mut query: Query<(&mut Sprite, &mut Flower)>) {
    for (mut sprite, mut flower) in &mut query {
        flower.timer.tick(time.delta());

        if flower.timer.just_finished() {
            flower.current_index = (flower.current_index + 1) % flower.frames.len();
            sprite.image = flower.frames[flower.current_index].clone();

            let mut rng = rand::thread_rng();
            let new_duration = rng.gen_range(0.5..2.5);
            flower
                .timer
                .set_duration(std::time::Duration::from_secs_f32(new_duration));
            flower.timer.reset();
        }
    }
}

fn asset_path(relative_path: &str) -> String {
    let normalized = relative_path.replace('\\', "/");

    let mut base = env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    base.pop();

    if base.join("assets").exists() == false {
        base.push("..");
        if base.join("assets").exists() == false {
            base.push("..");
        }
    }

    let full_path = base.join("assets").join(&normalized);
    let full_path_str = full_path.to_string_lossy().replace('\\', "/");

    if full_path_str.contains("/assets/") {
        full_path_str.split("/assets/").last().unwrap().to_string()
    } else {
        normalized
    }
}
