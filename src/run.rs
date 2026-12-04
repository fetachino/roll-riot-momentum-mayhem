use crate::state::AppState;
use avian3d::prelude::*;
use bevy::prelude::*;

#[derive(Resource, Debug, Clone, PartialEq, Default)]
pub struct RunStats {
    pub elapsed_seconds: f32,
    pub collectibles: u32,
    pub score: u32,
    pub peak_speed: f32,
}

pub fn add_collectible_score(stats: &mut RunStats, points: u32) {
    stats.collectibles += 1;
    stats.score += points;
}

pub fn complete_run(stats: &mut RunStats, peak_speed: f32) {
    stats.peak_speed = peak_speed;
    stats.score += (peak_speed * 10.0).round() as u32;
}

#[derive(Component)]
pub struct Collectible;

#[derive(Component)]
pub struct CheckpointMarker {
    pub spawn: Vec3,
}

#[derive(Component)]
pub struct FinishGate;

#[derive(Component)]
pub struct BoostPad;

#[derive(Resource, Default)]
pub struct RunProgress {
    pub checkpoint: Vec3,
}

#[derive(Component)]
pub struct TitleUi;

#[derive(Component)]
pub struct HudUi;

#[derive(Component)]
pub struct HudText;

#[derive(Component)]
pub struct FinishUi;

#[derive(Component)]
pub struct PauseUi;

pub struct RunPlugin;

impl Plugin for RunPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunStats>()
            .init_resource::<RunProgress>()
            .add_systems(Startup, setup_ui)
            .add_systems(OnEnter(crate::state::AppState::Playing), setup_run_objects)
            .add_systems(
                Update,
                (
                    handle_run_navigation,
                    update_hud,
                    collect_items,
                    activate_checkpoints,
                    activate_boosts,
                    finish_run,
                    recover_player,
                ),
            )
            .add_systems(OnEnter(AppState::Playing), reset_run);
    }
}

fn setup_ui(mut commands: Commands) {
    commands
        .spawn((
            TitleUi,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.08, 0.20, 0.92)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("ROLL RIOT"),
                TextFont::from_font_size(72.0),
                TextColor(Color::srgb(1.0, 0.78, 0.16)),
            ));
            parent.spawn((
                Text::new("MOMENTUM MAYHEM"),
                TextFont::from_font_size(38.0),
                TextColor(Color::srgb(0.42, 0.86, 1.0)),
            ));
            parent.spawn((
                Text::new("Choose: 1 Tutorial  2 Boost  3 Precision  4 Aerial  5 Mayhem"),
                TextFont::from_font_size(20.0),
                TextColor(Color::srgb(0.42, 0.86, 1.0)),
            ));
            parent.spawn((
                Text::new("Press 1-5, then Enter to launch"),
                TextFont::from_font_size(24.0),
                TextColor(Color::WHITE),
            ));
            parent.spawn((
                Text::new("WASD / arrows  move   |   Space  brake   |   E  jump"),
                TextFont::from_font_size(18.0),
                TextColor(Color::srgba(1.0, 1.0, 1.0, 0.8)),
            ));
        });

    commands
        .spawn((
            PauseUi,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.05, 0.16, 0.82)),
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("PAUSED"),
                TextFont::from_font_size(58.0),
                TextColor(Color::srgb(1.0, 0.78, 0.16)),
            ));
            parent.spawn((
                Text::new("Press Escape to resume"),
                TextFont::from_font_size(24.0),
                TextColor(Color::WHITE),
            ));
        });

    commands
        .spawn((
            HudUi,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(62.0),
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                padding: UiRect::axes(Val::Px(24.0), Val::Px(12.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.05, 0.16, 0.74)),
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            parent.spawn((
                HudText,
                Text::new("TIME 0.0  |  SCORE 0000  |  RINGS 0/8"),
                TextFont::from_font_size(22.0),
                TextColor(Color::WHITE),
            ));
        });

    commands
        .spawn((
            FinishUi,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.08, 0.18, 0.88)),
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("COURSE COMPLETE"),
                TextFont::from_font_size(58.0),
                TextColor(Color::srgb(1.0, 0.78, 0.16)),
            ));
            parent.spawn((
                Text::new("Press R to replay"),
                TextFont::from_font_size(24.0),
                TextColor(Color::WHITE),
            ));
        });
}

fn setup_run_objects(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    level: Res<crate::levels::LevelSelection>,
    mut loaded: ResMut<crate::levels::RunObjectsLoaded>,
) {
    if loaded.0 {
        return;
    }
    loaded.0 = true;

    let ring_positions = level.ring_positions();

    for position in ring_positions {
        commands.spawn((
            Collectible,
            Mesh3d(meshes.add(Torus::new(0.18, 0.75))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.82, 0.12),
                emissive: LinearRgba::rgb(2.0, 1.2, 0.05),
                ..default()
            })),
            Transform::from_translation(position),
        ));
    }

    for (position, spawn) in [
        (Vec3::new(0.0, 1.0, -12.0), Vec3::new(0.0, 2.5, -8.0)),
        (Vec3::new(5.0, 4.5, -28.0), Vec3::new(5.0, 5.5, -24.0)),
    ] {
        commands.spawn((
            CheckpointMarker { spawn },
            Mesh3d(meshes.add(Cuboid::new(2.8, 0.35, 0.8))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.2, 0.95, 1.0),
                emissive: LinearRgba::rgb(0.1, 1.2, 1.8),
                ..default()
            })),
            Transform::from_translation(position),
        ));
    }

    commands.spawn((
        BoostPad,
        Mesh3d(meshes.add(Cuboid::new(2.5, 0.12, 4.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.15, 1.0),
            emissive: LinearRgba::rgb(0.8, 0.1, 2.0),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.53, -8.0),
    ));

    commands.spawn((
        FinishGate,
        Mesh3d(meshes.add(Torus::new(0.25, 2.2))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 1.0, 0.55),
            emissive: LinearRgba::rgb(0.1, 2.0, 0.7),
            ..default()
        })),
        Transform::from_translation(level.finish()),
    ));
}

fn reset_run(
    mut stats: ResMut<RunStats>,
    mut progress: ResMut<RunProgress>,
    level: Res<crate::levels::LevelSelection>,
    player: Query<Entity, With<crate::movement::PlayerBall>>,
    mut commands: Commands,
) {
    *stats = RunStats::default();
    progress.checkpoint = level.start();
    if let Ok(entity) = player.single() {
        commands
            .entity(entity)
            .insert(Transform::from_translation(level.start()));
    }
}

fn handle_run_navigation(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut level: ResMut<crate::levels::LevelSelection>,
    mut title: Query<
        &mut Visibility,
        (
            With<TitleUi>,
            Without<HudUi>,
            Without<FinishUi>,
            Without<PauseUi>,
        ),
    >,
    mut hud: Query<
        &mut Visibility,
        (
            With<HudUi>,
            Without<TitleUi>,
            Without<FinishUi>,
            Without<PauseUi>,
        ),
    >,
    mut finish: Query<
        &mut Visibility,
        (
            With<FinishUi>,
            Without<TitleUi>,
            Without<HudUi>,
            Without<PauseUi>,
        ),
    >,
    mut pause: Query<
        &mut Visibility,
        (
            With<PauseUi>,
            Without<TitleUi>,
            Without<HudUi>,
            Without<FinishUi>,
        ),
    >,
) {
    if *state == AppState::Title {
        if keyboard.just_pressed(KeyCode::Digit1) {
            level.index = 1;
        } else if keyboard.just_pressed(KeyCode::Digit2) {
            level.index = 2;
        } else if keyboard.just_pressed(KeyCode::Digit3) {
            level.index = 3;
        } else if keyboard.just_pressed(KeyCode::Digit4) {
            level.index = 4;
        } else if keyboard.just_pressed(KeyCode::Digit5) {
            level.index = 5;
        }
    }

    if *state == AppState::Title && keyboard.just_pressed(KeyCode::Enter) {
        next_state.set(AppState::Playing);
        if let Ok(mut visibility) = title.single_mut() {
            *visibility = Visibility::Hidden;
        }
        if let Ok(mut visibility) = hud.single_mut() {
            *visibility = Visibility::Visible;
        }
    }

    if *state == AppState::Playing && keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::Paused);
        if let Ok(mut visibility) = pause.single_mut() {
            *visibility = Visibility::Visible;
        }
    } else if *state == AppState::Paused && keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::Playing);
        if let Ok(mut visibility) = pause.single_mut() {
            *visibility = Visibility::Hidden;
        }
    }

    if *state == AppState::Completed && keyboard.just_pressed(KeyCode::KeyR) {
        next_state.set(AppState::Playing);
        if let Ok(mut visibility) = finish.single_mut() {
            *visibility = Visibility::Hidden;
        }
        if let Ok(mut visibility) = hud.single_mut() {
            *visibility = Visibility::Visible;
        }
    }
}

fn update_hud(
    state: Res<State<AppState>>,
    time: Res<Time>,
    level: Res<crate::levels::LevelSelection>,
    mut stats: ResMut<RunStats>,
    mut text: Query<&mut Text, With<HudText>>,
) {
    if *state == AppState::Playing {
        stats.elapsed_seconds += time.delta_secs();
    }

    if let Ok(mut text) = text.single_mut() {
        text.0 = format!(
            "{}  |  TIME {:.1}  |  SCORE {:04}  |  RINGS {}/8",
            level.name(),
            stats.elapsed_seconds,
            stats.score,
            stats.collectibles
        );
    }
}

fn collect_items(
    mut commands: Commands,
    player: Query<&Transform, With<crate::movement::PlayerBall>>,
    collectibles: Query<(Entity, &Transform), With<Collectible>>,
    mut stats: ResMut<RunStats>,
) {
    let Ok(player) = player.single() else { return };
    for (entity, transform) in &collectibles {
        if player.translation.distance(transform.translation) < 1.4 {
            commands.entity(entity).despawn();
            add_collectible_score(&mut stats, 250);
        }
    }
}

fn activate_checkpoints(
    mut progress: ResMut<RunProgress>,
    player: Query<&Transform, With<crate::movement::PlayerBall>>,
    checkpoints: Query<(&Transform, &CheckpointMarker)>,
) {
    let Ok(player) = player.single() else { return };
    for (transform, marker) in &checkpoints {
        if player.translation.distance(transform.translation) < 2.2 {
            progress.checkpoint = marker.spawn;
        }
    }
}

fn activate_boosts(
    player: Query<&Transform, With<crate::movement::PlayerBall>>,
    mut velocity: Query<&mut LinearVelocity, With<crate::movement::PlayerBall>>,
    pads: Query<&Transform, With<BoostPad>>,
) {
    let Ok(player) = player.single() else { return };
    let Ok(mut velocity) = velocity.single_mut() else {
        return;
    };
    for pad in &pads {
        if player.translation.distance(pad.translation) < 3.0 {
            velocity.z -= 5.0;
        }
    }
}

fn finish_run(
    state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
    player: Query<(&Transform, &LinearVelocity), With<crate::movement::PlayerBall>>,
    finish: Query<&Transform, With<FinishGate>>,
    mut stats: ResMut<RunStats>,
    mut finish_ui: Query<&mut Visibility, (With<FinishUi>, Without<HudUi>)>,
    mut hud: Query<&mut Visibility, (With<HudUi>, Without<FinishUi>)>,
) {
    if *state != AppState::Playing {
        return;
    }
    let Ok((player, velocity)) = player.single() else {
        return;
    };
    let Ok(finish) = finish.single() else { return };
    if player.translation.distance(finish.translation) < 3.0 {
        complete_run(&mut stats, velocity.0.length());
        next_state.set(AppState::Completed);
        if let Ok(mut visibility) = finish_ui.single_mut() {
            *visibility = Visibility::Visible;
        }
        if let Ok(mut visibility) = hud.single_mut() {
            *visibility = Visibility::Hidden;
        }
    }
}

fn recover_player(
    progress: Res<RunProgress>,
    mut player: Query<&mut Transform, With<crate::movement::PlayerBall>>,
) {
    let Ok(mut transform) = player.single_mut() else {
        return;
    };
    if transform.translation.y < -10.0 || transform.translation.z < -55.0 {
        transform.translation = progress.checkpoint;
    }
}

#[cfg(test)]
mod tests {
    use super::{RunStats, add_collectible_score, complete_run};

    #[test]
    fn collecting_items_awards_and_counts_them() {
        let mut stats = RunStats::default();
        add_collectible_score(&mut stats, 250);

        assert_eq!(stats.collectibles, 1);
        assert_eq!(stats.score, 250);
    }

    #[test]
    fn completion_bonus_rewards_remaining_speed() {
        let mut stats = RunStats {
            elapsed_seconds: 42.0,
            collectibles: 3,
            score: 750,
            ..RunStats::default()
        };

        complete_run(&mut stats, 12.5);

        assert_eq!(stats.elapsed_seconds, 42.0);
        assert_eq!(stats.score, 875);
        assert_eq!(stats.peak_speed, 12.5);
    }
}
