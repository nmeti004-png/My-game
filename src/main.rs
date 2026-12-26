use bevy::prelude::*;
use rand::Rng;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Tree;

#[derive(Component)]
struct Rock;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (move_player, follow_camera))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // พื้นดิน
    commands.spawn(PbrBundle {
        mesh: meshes.add(Plane3d::default().mesh().size(200.0, 200.0)),
        material: materials.add(Color::srgb(0.3, 0.6, 0.3)),
        ..default()
    });

    // แสงอาทิตย์
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            shadows_enabled: true,
            ..default()
        },
        transform: Transform::from_xyz(10.0, 20.0, 10.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });

    // ตัวละคร
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Capsule3d::new(0.4, 1.0)),
            material: materials.add(Color::srgb(0.9, 0.5, 0.2)),
            transform: Transform::from_xyz(0.0, 0.9, 0.0),
            ..default()
        },
        Player,
    ));

    // กล้อง
    commands.spawn(Camera3dBundle {
        transform: Transform::from_xyz(0.0, 6.0, 10.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });

    // ต้นไม้และหิน สุ่มวางทั่วแผนที่
    let mut rng = rand::thread_rng();
    let trunk = meshes.add(Cylinder::new(0.3, 2.0));
    let leaves = meshes.add(Sphere::new(1.2));
    let rock = meshes.add(Sphere::new(0.6));
    let brown = materials.add(Color::srgb(0.4, 0.25, 0.1));
    let green = materials.add(Color::srgb(0.1, 0.45, 0.1));
    let grey = materials.add(Color::srgb(0.5, 0.5, 0.5));

    for _ in 0..150 {
        let x = rng.gen_range(-90.0..90.0);
        let z = rng.gen_range(-90.0..90.0);
        commands
            .spawn((
                PbrBundle {
                    mesh: trunk.clone(),
                    material: brown.clone(),
                    transform: Transform::from_xyz(x, 1.0, z),
                    ..default()
                },
                Tree,
            ))
            .with_children(|p| {
                p.spawn(PbrBundle {
                    mesh: leaves.clone(),
                    material: green.clone(),
                    transform: Transform::from_xyz(0.0, 1.8, 0.0),
                    ..default()
                });
            });
    }

    for _ in 0..80 {
        let x = rng.gen_range(-90.0..90.0);
        let z = rng.gen_range(-90.0..90.0);
        commands.spawn((
            PbrBundle {
                mesh: rock.clone(),
                material: grey.clone(),
                transform: Transform::from_xyz(x, 0.4, z),
                ..default()
            },
            Rock,
        ));
    }
}

fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut q: Query<&mut Transform, With<Player>>,
) {
    let mut t = q.single_mut();
    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) { dir.z -= 1.0; }
    if keys.pressed(KeyCode::KeyS) { dir.z += 1.0; }
    if keys.pressed(KeyCode::KeyA) { dir.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) { dir.x += 1.0; }
    if dir != Vec3::ZERO {
        t.translation += dir.normalize() * 6.0 * time.delta_seconds();
    }
}

fn follow_camera(
    player: Query<&Transform, (With<Player>, Without<Camera3d>)>,
    mut cam: Query<&mut Transform, With<Camera3d>>,
) {
    let p = player.single();
    let mut c = cam.single_mut();
    c.translation = p.translation + Vec3::new(0.0, 6.0, 10.0);
    c.look_at(p.translation, Vec3::Y);
}
