use bevy::prelude::*;
use bevy::window::WindowResolution;

#[derive(Component)]
struct PlayerCar {
    speed: f32,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Liberty Rust // Native Prototype".into(),
                resolution: WindowResolution::new(1280.0, 720.0),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(AmbientLight {
            color: Color::srgb(0.65, 0.72, 0.82),
            brightness: 280.0,
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (drive_car, follow_camera))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn(PbrBundle {
        mesh: meshes.add(Plane3d::default().mesh().size(300.0, 300.0)),
        material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.20, 0.23),
            perceptual_roughness: 0.55,
            ..default()
        }),
        ..default()
    });

    let building_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.35, 0.40),
        perceptual_roughness: 0.8,
        ..default()
    });
    for i in -3_i32..=3 {
        for j in -3_i32..=3 {
            if i == 0 || j == 0 {
                continue;
            }
            let h = 18.0 + ((i * 7 + j * 13).abs() % 35) as f32;
            commands.spawn(PbrBundle {
                mesh: meshes.add(Cuboid::new(22.0, h, 22.0)),
                material: building_mat.clone(),
                transform: Transform::from_xyz(i as f32 * 40.0, h * 0.5, j as f32 * 40.0),
                ..default()
            });
        }
    }

    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Cuboid::new(2.1, 1.1, 4.6)),
            material: materials.add(StandardMaterial {
                base_color: Color::srgb(0.55, 0.12, 0.15),
                metallic: 0.65,
                perceptual_roughness: 0.25,
                ..default()
            }),
            transform: Transform::from_xyz(0.0, 0.55, 0.0),
            ..default()
        },
        PlayerCar { speed: 0.0 },
    ));

    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            shadows_enabled: true,
            illuminance: 9000.0,
            color: Color::srgb(0.92, 0.95, 1.0),
            ..default()
        },
        transform: Transform::from_xyz(45.0, 75.0, 35.0).looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });

    commands.spawn(Camera3dBundle {
        transform: Transform::from_xyz(0.0, 8.0, 16.0).looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });
}

fn drive_car(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Transform, &mut PlayerCar)>,
) {
    let dt = time.delta_seconds();
    for (mut tf, mut car) in &mut query {
        let mut throttle = 0.0;
        if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
            throttle += 1.0;
        }
        if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
            throttle -= 0.7;
        }
        if keys.pressed(KeyCode::Space) {
            car.speed *= 0.15_f32.powf(dt);
        }

        car.speed = (car.speed + throttle * 32.0 * dt).clamp(-16.0, 48.0);
        car.speed *= 0.55_f32.powf(dt);

        let mut steer = 0.0;
        if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
            steer += 1.0;
        }
        if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
            steer -= 1.0;
        }

        if car.speed.abs() > 0.3 {
            tf.rotate_y(steer * 1.9 * dt * car.speed.signum());
        }

        let forward = tf.forward();
        tf.translation += forward * car.speed * dt;
    }
}

fn follow_camera(
    time: Res<Time>,
    cars: Query<&Transform, (With<PlayerCar>, Without<Camera3d>)>,
    mut cams: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok(car_tf) = cars.get_single() else { return; };
    let Ok(mut cam_tf) = cams.get_single_mut() else { return; };

    let desired = car_tf.translation + car_tf.back() * 12.0 + Vec3::Y * 5.2;
    let alpha = 1.0 - 0.002_f32.powf(time.delta_seconds());
    cam_tf.translation = cam_tf.translation.lerp(desired, alpha);
    cam_tf.look_at(car_tf.translation + Vec3::Y * 1.4, Vec3::Y);
}
