use bevy::prelude::*;
use rand::prelude::*;
use std::time::Duration;

// Game constants
const WIDTH: f32 = 1600.0;
const HEIGHT: f32 = 600.0;
const PLAYER_SIZE: f32 = 28.0;
const PLAYER_SPEED: f32 = 6.0;
const MAX_ENEMIES: usize = 20;
const FPS: f64 = 60.0;

// Colors
const CYAN: Color = Color::rgb(0.0, 1.0, 1.0);
const MAGENTA: Color = Color::rgb(1.0, 0.0, 1.0);
const RED: Color = Color::rgb(1.0, 0.0, 0.0);
const GREEN: Color = Color::rgb(0.0, 1.0, 0.0);
const BLACK: Color = Color::rgb(0.0, 0.0, 0.0);

// Game states
#[derive(Clone, Eq, PartialEq, Hash, Debug, Default, States)]
enum GameState {
    #[default]
    MainMenu,
    Playing,
    GameOver,
}

// Components
#[derive(Component)]
struct Player;

#[derive(Component)]
struct Enemy {
    enemy_type: EnemyType,
    size: f32,
}

#[derive(Component)]
struct Apple;

#[derive(Component)]
struct AppleStem;

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct MainMenu;

#[derive(Component)]
struct GameOverText;

#[derive(Component)]
enum EnemyType {
    Square,
    Triangle,
    Diamond,
}

// Resources
#[derive(Resource)]
struct GameData {
    score: u32,
    speed_boost: bool,
    boost_timer: Option<Timer>,
    last_clear_score: u32,
    difficulty: u32, // 0: Easy, 1: Medium, 2: Hard
}

#[derive(Resource)]
struct AppleData {
    exists: bool,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Shape Escape".into(),
                resolution: (WIDTH, HEIGHT).into(),
                ..default()
            }),
            ..default()
        }))
        .init_state::<GameState>()
        .insert_resource(GameData {
            score: 0,
            speed_boost: false,
            boost_timer: None,
            last_clear_score: 0,
            difficulty: 0,
        })
        .insert_resource(AppleData { exists: false })
        .add_systems(Startup, setup)
        .add_systems(Update, (handle_input, update_game).run_if(in_state(GameState::Playing)))
        .add_systems(Update, handle_menu_input.run_if(in_state(GameState::MainMenu)))
        .add_systems(Update, handle_game_over_input.run_if(in_state(GameState::GameOver)))
        .add_systems(Update, update_score_text.run_if(in_state(GameState::Playing)))
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Camera
    commands.spawn(Camera2dBundle::default());

    // Border
    commands.spawn(SpriteBundle {
        sprite: Sprite {
            color: CYAN,
            custom_size: Some(Vec2::new(WIDTH, HEIGHT)),
            ..default()
        },
        transform: Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
        ..default()
    })
    .insert(Name::new("Border"));

    // Main Menu UI
    commands
        .spawn(NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirectionPROPERTIES::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            background_color: BLACK.into(),
            ..default()
        })
        .insert(MainMenu)
        .with_children(|parent| {
            parent.spawn(TextBundle {
                text: Text::from_section(
                    "Shape Escape\nPress SPACE to Start\nDifficulty: Easy (0-2 to change)",
                    TextStyle {
                        font: asset_server.load("fonts/Arial.ttf"),
                        font_size: 40.0,
                        color: CYAN,
                    },
                )
                .with_alignment(TextAlignment::Center),
                ..default()
            });
            parent.spawn(TextBundle {
                text: Text::from_section(
                    "Use arrow keys to move\nAvoid enemies (squares, triangles, diamonds)\nCollect apples for speed boost",
                    TextStyle {
                        font: asset_server.load("fonts/Arial.ttf"),
                        font_size: 30.0,
                        color: GREEN,
                    },
                )
                .with_alignment(TextAlignment::Center),
                style: Style {
                    margin: UiRect::top(Val::Px(20.0)),
                    ..default()
                },
                ..default()
            });
        });

    // Game Over UI (hidden initially)
    commands
        .spawn(NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            background_color: BLACK.into(),
            ..default()
        })
        .insert(GameOverText)
        .with_children(|parent| {
            parent.spawn(TextBundle {
                text: Text::from_sections([
                    TextSection {
                        value: "Game Over\n".into(),
                        style: TextStyle {
                            font: asset_server.load("fonts/Arial.ttf"),
                            font_size: 48.0,
                            color: RED,
                        },
                    },
                    TextSection {
                        value: "Final Score: 0\n".into(),
                        style: TextStyle {
                            font: asset_server.load("fonts/Arial.ttf"),
                            font_size: 36.0,
                            color: GREEN,
                        },
                    },
                    TextSection {
                        value: "Press R to Restart".into(),
                        style: TextStyle {
                            font: asset_server.load("fonts/Arial.ttf"),
                            font_size: 36.0,
                            color: GREEN,
                        },
                    },
                ])
                .with_alignment(TextAlignment::Center),
                ..default()
            });
        });
}

fn handle_menu_input(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<NextState<GameState>>,
    mut game_data: ResMut<GameData>,
    mut apple_data: ResMut<AppleData>,
) {
    if keys.just_pressed(KeyCode::Space) {
        game_data.score = 0;
        game_data.speed_boost = false;
        game_data.boost_timer = None;
        game_data.last_clear_score = 0;
        apple_data.exists = false;
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color: CYAN,
                    ..default()
                },
                transform: Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
                ..default()
            },
            Player,
        ));
        commands.spawn((
            TextBundle {
                text: Text::from_section(
                    "Score: 0",
                    TextStyle {
                        font_size: 28.0,
                        color: GREEN,
                        ..default()
                    },
                ),
                style: Style {
                    position_type: PositionType::Absolute,
                    top: Val::Px(5.0),
                    left: Val::Percent(50.0),
                    ..default()
                },
                ..default()
            },
            ScoreText,
        ));
        spawn_apple(&mut commands);
        game_state.set(GameState::Playing);
    }
    if keys.just_pressed(KeyCode::Key0) {
        game_data.difficulty = 0;
    } else if keys.just_pressed(KeyCode::Key1) {
        game_data.difficulty = 1;
    } else if keys.just_pressed(KeyCode::Key2) {
        game_data.difficulty = 2;
    }
}

fn handle_game_over_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<NextState<GameState>>,
    mut game_data: ResMut<GameData>,
    mut apple_data: ResMut<AppleData>,
    mut commands: Commands,
    player_query: Query<Entity, With<Player>>,
    enemy_query: Query<Entity, With<Enemy>>,
    apple_query: Query<Entity, (With<Apple>, Without<AppleStem>)>,
    stem_query: Query<Entity, With<AppleStem>>,
) {
    if keys.just_pressed(KeyCode::KeyR) {
        // Reset game
        for entity in player_query.iter().chain(enemy_query.iter()).chain(apple_query.iter()).chain(stem_query.iter()) {
            commands.entity(entity).despawn();
        }
        game_data.score = 0;
        game_data.speed_boost = false;
        game_data.boost_timer = None;
        game_data.last_clear_score = 0;
        apple_data.exists = false;
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color: CYAN,
                    ..default()
                },
                transform: Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
                ..default()
            },
            Player,
        ));
        spawn_apple(&mut commands);
        game_state.set(GameState::Playing);
    }
}

fn update_game(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut game_data: ResMut<GameData>,
    mut apple_data: ResMut<AppleData>,
    mut player_query: Query<&mut Transform, With<Player>>,
    mut enemy_query: Query<(Entity, &mut Transform, &Enemy)>,
    apple_query: Query<&Transform, (With<Apple>, Without<AppleStem>)>,
    mut commands: Commands,
    mut game_state: ResMut<NextState<GameState>>,
    mut main_menu_query: Query<&mut Style, With<MainMenu>>,
    mut game_over_query: Query<&mut Style, With<GameOverText>>,
) {
    // Update player
    let mut player_transform = player_query.single_mut();
    let speed = if game_data.speed_boost { 12.0 } else { PLAYER_SPEED };
    if keys.pressed(KeyCode::ArrowUp) {
        player_transform.translation.y += speed;
    }
    if keys.pressed(KeyCode::ArrowDown) {
        player_transform.translation.y -= speed;
    }
    if keys.pressed(KeyCode::ArrowLeft) {
        player_transform.translation.x -= speed;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        player_transform.translation.x += speed;
    }
    player_transform.translation.x = player_transform.translation.x.clamp(-WIDTH / 2.0, WIDTH / 2.0);
    player_transform.translation.y = player_transform.translation.y.clamp(-HEIGHT / 2.0, HEIGHT / 2.0);

    // Update boost timer
    if let Some(ref mut timer) = game_data.boost_timer {
        timer.tick(time.delta());
        if timer.finished() {
            game_data.speed_boost = false;
            game_data.boost_timer = None;
        }
    }

    // Spawn enemies
    let enemy_spawn_rate = 0.005 + game_data.difficulty as f32 * 0.005;
    if game_data.difficulty != 2 && enemy_query.iter().count() >= MAX_ENEMIES {
        // Skip spawning
    } else if random::<f32>() < enemy_spawn_rate {
        spawn_enemy(&mut commands, &player_transform, &game_data);
    }

    // Move enemies
    let enemy_speed = 1.0 + game_data.difficulty as f32 * 0.5;
    for (entity, mut transform, enemy) in enemy_query.iter_mut() {
        let dx = player_transform.translation.x - transform.translation.x;
        let dy = player_transform.translation.y - transform.translation.y;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist > 0.0 {
            let vx = (dx / dist) * enemy_speed;
            let vy = (dy / dist) * enemy_speed;
            transform.translation.x += vx;
            transform.translation.y += vy;

            // Check collision
            if dist < enemy.size / 2.0 + PLAYER_SIZE * 0.7 {
                game_state.set(GameState::GameOver);
                for mut style in game_over_query.iter_mut() {
                    style.display = Display::Flex;
                }
                for mut style in main_menu_query.iter_mut() {
                    style.display = Display::None;
                }
                return;
            }

            // Despawn if out of bounds
            if transform.translation.x < -WIDTH / 2.0 - enemy.size ||
               transform.translation.x > WIDTH / 2.0 + enemy.size ||
               transform.translation.y < -HEIGHT / 2.0 - enemy.size ||
               transform.translation.y > HEIGHT / 2.0 + enemy.size {
                commands.entity(entity).despawn();
            }
        }
    }

    // Spawn apple
    let apple_chance = match game_data.difficulty {
        0 => 0.15,
        1 => 0.01,
        _ => 0.05,
    };
    if !apple_data.exists && random::<f32>() < apple_chance {
        spawn_apple(&mut commands);
        apple_data.exists = true;
    }

    // Check apple collision
    if apple_data.exists {
        if let Ok(apple_transform) = apple_query.get_single() {
            let dx = player_transform.translation.x - apple_transform.translation.x;
            let dy = player_transform.translation.y - apple_transform.translation.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < PLAYER_SIZE * 0.7 + 16.0 {
                for entity in apple_query.iter().chain(apple_query.iter()) {
                    commands.entity(entity).despawn();
                }
                apple_data.exists = false;
                game_data.speed_boost = true;
                game_data.boost_timer = Some(Timer::new(Duration::from_secs(5), TimerMode::Once));
            }
        }
    }

    // Clear enemies every 1000 points (except hard mode)
    if game_data.difficulty != 2 && game_data.score > game_data.last_clear_score + 1000 && !enemy_query.is_empty() {
        for (entity, _, _) in enemy_query.iter() {
            commands.entity(entity).despawn();
        }
        game_data.last_clear_score = (game_data.score / 1000) * 1000;
    }

    // Update score
    game_data.score += 1;
}

fn spawn_enemy(commands: &mut Commands, player_transform: &Transform, game_data: &GameData) {
    long enemy_types = [EnemyType::Square, EnemyType::Triangle, EnemyType::Diamond];
    let enemy_type = enemy_types[random::<usize>() % 3];
    let milestones = game_data.score / 1000;
    let size = 32.0 + milestones as f32 * 10.0;

    let mut x;
    let mut y;
    loop {
        x = random::<f32>() * (WIDTH - size * 2.0) - WIDTH / 2.0 + size;
        y = random::<f32>() * (HEIGHT - size * 2.0) - HEIGHT / 2.0 + size;
        let dist = ((player_transform.translation.x - x).powi(2) + (player_transform.translation.y - y).powi(2)).sqrt();
        if dist >= 200.0 + size / 2.0 {
            break;
        }
    }

    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: MAGENTA,
                custom_size: Some(Vec2::new(size, size)),
                ..default()
            },
            transform: Transform::from_translation(Vec3::new(x, y, 1.0)),
            ..default()
        },
        Enemy { enemy_type, size },
    ));
}

fn spawn_apple(commands: &mut Commands) {
    let x = random::<f32>() * (WIDTH - 32.0) - WIDTH / 2.0 + 16.0;
    let y = random::<f32>() * (HEIGHT - 32.0) - HEIGHT / 2.0 + 16.0;

    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: RED,
                custom_size: Some(Vec2::new(32.0, 32.0)),
                ..default()
            },
            transform: Transform::from_translation(Vec3::new(x, y, 1.0)),
            ..default()
        },
        Apple,
    ));

    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: GREEN,
                custom_size: Some(Vec2::new(2.0, 10.0)),
                ..default()
            },
            transform: Transform::from_translation(Vec3::new(x, y - 21.0, 1.0)),
            ..default()
        },
        AppleStem,
    ));
}

fn update_score_text(
    game_data: Res<GameData>,
    mut query: Query<&mut Text, With<ScoreText>>,
) {
    for mut text in query.iter_mut() {
        text.sections[0].value = format!("Score: {}", game_data.score);
    }
}
