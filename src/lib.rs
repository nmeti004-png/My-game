#[cfg(target_os = "android")]
use bevy::prelude::*;

#[cfg(target_os = "android")]
#[bevy_main]
fn main() {
    // โค้ดเกมอยู่ใน main.rs แต่ชุดแรกให้เริ่มจากฉากง่ายๆ ก่อน
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup_android)
        .run();
}

#[cfg(target_os = "android")]
fn setup_android(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn(PbrBundle {
        mesh: meshes.add(Plane3d::default().mesh().size(200.0, 200.0)),
        material: materials.add(Color::srgb(0.3, 0.6, 0.3)),
        ..default()
    });

    commands.spawn(PbrBundle {
        mesh: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        material: materials.add(Color::srgb(0.9, 0.5, 0.2)),
        transform: Transform::from_xyz(0.0, 0.5, 0.0),
        ..default()
    });

    commands.spawn(DirectionalLightBundle {
        transform: Transform::from_xyz(5.0, 10.0, 5.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });

    commands.spawn(Camera3dBundle {
        transform: Transform::from_xyz(0.0, 4.0, 8.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });
}
