use avian3d::prelude::*;
use bevy::math::Vec3;
use bevy::prelude::*;

#[derive(Component)]
pub struct PlayerBall;

#[derive(Component)]
pub struct FollowCamera;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PhysicsPlugins::default())
            .add_systems(OnEnter(crate::state::AppState::Playing), setup_course)
            .add_systems(FixedUpdate, (apply_movement, apply_jump, rotate_ball))
            .add_systems(Update, follow_ball);
    }
}

fn setup_course(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    level: Res<crate::levels::LevelSelection>,
    mut loaded: ResMut<crate::levels::CourseLoaded>,
) {
    if loaded.0 {
        return;
    }
    loaded.0 = true;
    commands.spawn((
        PlayerBall,
        RigidBody::Dynamic,
        Collider::sphere(0.75),
        LinearVelocity(Vec3::ZERO),
        AngularVelocity(Vec3::ZERO),
        Mesh3d(meshes.add(Sphere::new(0.75))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.25, 0.12),
            perceptual_roughness: 0.35,
            metallic: 0.15,
            ..default()
        })),
        Transform::from_translation(level.start()),
    ));

    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(16.0, 0.25, 16.0),
        Mesh3d(meshes.add(Cuboid::new(32.0, 0.5, 32.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.38, 0.92),
            perceptual_roughness: 0.7,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.25, 0.0),
    ));

    let platforms = match level.index {
        2 => [
            (
                Vec3::new(0.0, 1.0, -12.0),
                Vec3::new(8.0, 0.5, 5.0),
                Color::srgb(0.2, 0.75, 0.45),
            ),
            (
                Vec3::new(0.0, 2.0, -22.0),
                Vec3::new(6.0, 0.5, 7.0),
                Color::srgb(1.0, 0.75, 0.12),
            ),
            (
                Vec3::new(0.0, 3.0, -32.0),
                Vec3::new(7.0, 0.5, 7.0),
                Color::srgb(0.85, 0.32, 0.72),
            ),
        ],
        3 => [
            (
                Vec3::new(-8.0, 2.0, -4.0),
                Vec3::new(5.0, 0.5, 6.0),
                Color::srgb(0.2, 0.75, 0.45),
            ),
            (
                Vec3::new(-2.0, 4.0, -14.0),
                Vec3::new(4.0, 0.5, 5.0),
                Color::srgb(1.0, 0.75, 0.12),
            ),
            (
                Vec3::new(-8.0, 6.0, -28.0),
                Vec3::new(7.0, 0.5, 7.0),
                Color::srgb(0.85, 0.32, 0.72),
            ),
        ],
        4 => [
            (
                Vec3::new(8.0, 2.0, -6.0),
                Vec3::new(5.0, 0.5, 6.0),
                Color::srgb(0.2, 0.75, 0.45),
            ),
            (
                Vec3::new(2.0, 5.0, -16.0),
                Vec3::new(4.0, 0.5, 5.0),
                Color::srgb(1.0, 0.75, 0.12),
            ),
            (
                Vec3::new(8.0, 5.0, -30.0),
                Vec3::new(7.0, 0.5, 7.0),
                Color::srgb(0.85, 0.32, 0.72),
            ),
        ],
        5 => [
            (
                Vec3::new(6.0, 4.0, 0.0),
                Vec3::new(6.0, 0.5, 6.0),
                Color::srgb(0.2, 0.75, 0.45),
            ),
            (
                Vec3::new(-2.0, 8.0, -18.0),
                Vec3::new(5.0, 0.5, 6.0),
                Color::srgb(1.0, 0.75, 0.12),
            ),
            (
                Vec3::new(-8.0, 7.0, -34.0),
                Vec3::new(7.0, 0.5, 7.0),
                Color::srgb(0.85, 0.32, 0.72),
            ),
        ],
        _ => [
            (
                Vec3::new(0.0, 1.0, -12.0),
                Vec3::new(8.0, 0.5, 5.0),
                Color::srgb(0.2, 0.75, 0.45),
            ),
            (
                Vec3::new(-7.0, 2.0, -20.0),
                Vec3::new(5.0, 0.5, 7.0),
                Color::srgb(1.0, 0.75, 0.12),
            ),
            (
                Vec3::new(5.0, 3.0, -28.0),
                Vec3::new(7.0, 0.5, 7.0),
                Color::srgb(0.85, 0.32, 0.72),
            ),
        ],
    };

    for (position, size, color) in platforms {
        commands.spawn((
            RigidBody::Static,
            Collider::cuboid(size.x, size.y, size.z),
            Mesh3d(meshes.add(Cuboid::new(size.x * 2.0, size.y * 2.0, size.z * 2.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: 0.6,
                ..default()
            })),
            Transform::from_translation(position),
        ));
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 18_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(8.0, 18.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        FollowCamera,
        Camera3d::default(),
        Transform::from_xyz(0.0, 7.0, 15.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));
}

fn apply_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut LinearVelocity, With<PlayerBall>>,
) {
    let mut input = Vec2::ZERO;
    if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
        input.y += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
        input.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
        input.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
        input.x += 1.0;
    }

    if let Ok(mut velocity) = query.single_mut() {
        if input != Vec2::ZERO {
            let acceleration = movement_acceleration((input.x, -input.y), 12.0, 0.0, 18.0);
            velocity.x += acceleration.x * time.delta_secs();
            velocity.z += acceleration.z * time.delta_secs();
        }

        let braking = keyboard.pressed(KeyCode::Space);
        if braking {
            velocity.x = clamp_after_brake(velocity.x, 18.0, time.delta_secs());
            velocity.z = clamp_after_brake(velocity.z, 18.0, time.delta_secs());
        }

        let planar = Vec3::new(velocity.x, 0.0, velocity.z);
        if planar.length() > 18.0 {
            let limited = planar.normalize() * 18.0;
            velocity.x = limited.x;
            velocity.z = limited.z;
        }
    }
}

fn apply_jump(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut LinearVelocity, With<PlayerBall>>,
) {
    if keyboard.just_pressed(KeyCode::KeyE) {
        if let Ok(mut velocity) = query.single_mut() {
            velocity.y = velocity.y.max(6.5);
        }
    }
}

fn rotate_ball(
    time: Res<Time>,
    mut query: Query<(&LinearVelocity, &mut AngularVelocity), With<PlayerBall>>,
) {
    if let Ok((velocity, mut angular)) = query.single_mut() {
        let delta = time.delta_secs();
        angular.x = velocity.z / 0.75;
        angular.z = -velocity.x / 0.75;
        angular.x = angular.x.clamp(-12.0, 12.0);
        angular.z = angular.z.clamp(-12.0, 12.0);
        let _ = delta;
    }
}

fn follow_ball(
    player: Query<&Transform, With<PlayerBall>>,
    mut camera: Query<&mut Transform, (With<FollowCamera>, Without<PlayerBall>)>,
) {
    if let (Ok(player), Ok(mut camera)) = (player.single(), camera.single_mut()) {
        let target = player.translation + Vec3::new(0.0, 5.5, 10.5);
        camera.translation = camera.translation.lerp(target, 0.08);
        camera.look_at(player.translation + Vec3::new(0.0, 1.0, -2.0), Vec3::Y);
    }
}

pub fn movement_acceleration(
    planar_input: (f32, f32),
    acceleration: f32,
    brake: f32,
    max_speed: f32,
) -> Vec3 {
    let mut input = Vec3::new(planar_input.0, 0.0, planar_input.1);
    let input_length = input.length();
    if input_length > 1.0 {
        input /= input_length;
    }

    let brake_scale = 1.0 - brake.clamp(0.0, 1.0);
    let speed_scale = max_speed.max(0.0) / max_speed.max(1.0);
    input * acceleration * brake_scale * speed_scale
}

pub fn clamp_after_brake(speed: f32, deceleration: f32, delta_seconds: f32) -> f32 {
    (speed - deceleration.max(0.0) * delta_seconds.max(0.0)).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::movement_acceleration;

    #[test]
    fn steering_accelerates_forward_without_changing_vertical_velocity() {
        let planar = movement_acceleration((1.0, 0.0), 6.0, 0.0, 12.0);

        assert!((planar.x - 6.0).abs() < 1e-5);
        assert!((planar.z - 0.0).abs() < 1e-5);
    }

    #[test]
    fn braking_clamps_speed_without_reversing() {
        let speed = crate::movement::clamp_after_brake(4.0, 8.0, 0.6);

        assert!((speed - 0.0).abs() < 1e-5);
    }
}
