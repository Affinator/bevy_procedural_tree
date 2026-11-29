use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::input::mouse::{AccumulatedMouseMotion, MouseWheel};
use bevy::prelude::*;

use bevy_procedural_tree::settings::GlobalTreeMeshSettings;
use bevy_procedural_tree::settings::TreeMeshSettings;

use bevy_procedural_tree::{Tree, TreeProceduralGenerationPlugin};

#[cfg(feature = "inspector")]
use bevy_inspector_egui::bevy_egui::EguiPlugin;
#[cfg(feature = "inspector")]
use bevy_inspector_egui::quick::{ResourceInspectorPlugin, WorldInspectorPlugin};

#[cfg(feature = "perf_ui")]
use bevy::dev_tools::fps_overlay::FpsOverlayPlugin;

/// Single source of truth for the whole scene.
///
/// Everything visible — base, light, camera and the trees — is driven by this
/// resource. Replace the `Default` impl (or swap the resource out at startup)
/// to reconfigure the entire scene without touching the setup logic.
#[derive(Resource, Debug, Clone)]
struct SceneConfig {
    /// Radius of the circular ground base.
    base_radius: f32,
    /// Position of the key light.
    light_position: Vec3,
    /// Position of the camera.
    camera_position: Vec3,
    /// Point the camera looks at (and orbits around).
    camera_focus: Vec3,
    /// The trees to spawn.
    trees: Vec<TreeSpec>,
}

/// One tree in the scene.
#[derive(Debug, Clone)]
struct TreeSpec {
    /// Seed for the tree's RNG (seed + settings = same tree).
    seed: u64,
    /// World position of the tree base.
    position: Vec3,
    /// If true, the tree uses a local `TreeMeshSettings::default()` override;
    /// otherwise it falls back to the global `GlobalTreeMeshSettings` resource.
    use_local_settings: bool,
}

impl Default for SceneConfig {
    fn default() -> Self {
        Self {
            base_radius: 7.5,
            light_position: Vec3::new(4.0, 8.0, 4.0),
            camera_position: Vec3::new(-2.5, 2.0, 9.0),
            camera_focus: Vec3::new(0.0, 2.5, 0.0),
            trees: vec![
                TreeSpec {
                    seed: 0,
                    position: Vec3::new(0.0, 0.0, 0.0),
                    use_local_settings: false, // global settings
                },
                TreeSpec {
                    seed: 0,
                    position: Vec3::new(4.0, 0.0, -3.0),
                    use_local_settings: true, // local settings
                },
            ],
        }
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(AssetPlugin {
        mode: AssetMode::Unprocessed,
        ..default()
    }))
    .add_plugins(TreeProceduralGenerationPlugin)
    .init_resource::<SceneConfig>();

    #[cfg(feature = "inspector")]
    {
        app.register_type::<GizmoConfigStore>(); // no idea why this is needed, but the example panics without
        app.add_plugins(EguiPlugin::default())
            .add_plugins(WorldInspectorPlugin::new())
            .add_plugins(ResourceInspectorPlugin::<GlobalTreeMeshSettings>::default());
    }

    app.add_systems(Startup, setup)
        .add_systems(Update, orbit);

    #[cfg(feature = "perf_ui")]
    app.add_plugins(FpsOverlayPlugin::default());

    app.run();
}

/// Set up a simple 3D scene from the `SceneConfig` resource.
///
/// The ground, the light, and the camera are spawned via a Bevy Scene
/// Notation (BSN) scene list; all values come from the config (the BSN
/// macro hoists runtime expressions, so this is fully data-driven).
/// The trees are spawned with plain `commands.spawn` — their `Tree`
/// component carries `Option` material fields that can't be expressed in
/// BSN — but they are likewise driven entirely by the config.
fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    config: Res<SceneConfig>,
) {
    // Extract owned values so the BSN macro (which captures them) doesn't
    // hoist a borrow of the resource.
    let base_radius = config.base_radius;
    let light_position = config.light_position;
    let camera_position = config.camera_position;
    let camera_focus = config.camera_focus;

    // bark material (shared by the trees)
    let bark_texture_color: Handle<Image> = asset_server.load("textures/bark_willow/color.dds");
    let bark_texture_normal: Handle<Image> =
        asset_server.load("textures/bark_willow/normal_gl.dds");
    let bark_texture_roughness: Handle<Image> =
        asset_server.load("textures/bark_willow/roughness.dds");
    let bark_material = Some(MeshMaterial3d(materials.add(StandardMaterial {
        base_color_texture: Some(bark_texture_color),
        normal_map_texture: Some(bark_texture_normal),
        metallic_roughness_texture: Some(bark_texture_roughness),
        perceptual_roughness: 1.0,
        reflectance: 0.1,
        ..Default::default()
    })));

    // leaf material (shared by the trees)
    let leaf_texture_color: Handle<Image> =
        asset_server.load("textures/deciduous_leaves/color.dds");
    let leaf_texture_normal: Handle<Image> =
        asset_server.load("textures/deciduous_leaves/normal_gl.dds");
    let leaf_texture_roughness: Handle<Image> =
        asset_server.load("textures/deciduous_leaves/roughness.dds");
    let leaf_material = Some(MeshMaterial3d(materials.add(StandardMaterial {
        base_color_texture: Some(leaf_texture_color),
        normal_map_texture: Some(leaf_texture_normal),
        metallic_roughness_texture: Some(leaf_texture_roughness),
        perceptual_roughness: 1.0,
        reflectance: 0.1,
        cull_mode: None, // show leaves from both sides (makes the tree "fuller")
        double_sided: true,
        alpha_mode: AlphaMode::Mask(0.5),
        ..Default::default()
    })));

    commands.spawn_scene_list(bsn_list! {
        // circular base
        Mesh3d(asset_value(Circle::new(base_radius)))
        MeshMaterial3d::<StandardMaterial>(asset_value(Color::WHITE))
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
        --
        // light
        PointLight { shadow_maps_enabled: true }
        Transform::from_xyz(light_position.x, light_position.y, light_position.z)
        --
        // camera
        Camera3d
        Transform::from_xyz(camera_position.x, camera_position.y, camera_position.z).looking_at(camera_focus, Vec3::Y)
        Tonemapping::None
    });

    for tree_spec in &config.trees {
        commands.spawn((
            Tree {
                seed: tree_spec.seed,
                tree_mesh_settings_override: if tree_spec.use_local_settings {
                    Some(TreeMeshSettings::default())
                } else {
                    None
                },
                bark_material_override: bark_material.clone(),
                leaf_material_override: leaf_material.clone(),
            },
            Transform::from_xyz(tree_spec.position.x, tree_spec.position.y, tree_spec.position.z),
        ));
    }
}

fn orbit(
    mut camera: Single<&mut Transform, With<Camera>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut mouse_wheel_events: MessageReader<MouseWheel>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    config: Res<SceneConfig>,
) {
    let focus = config.camera_focus;
    let delta = mouse_motion.delta;

    // Limiting pitch stops some unexpected rotation past 90° up or down.
    const PITCH_LIMIT: f32 = core::f32::consts::FRAC_PI_2 - 0.0001;
    let mut orbit_distance: f32 = (camera.translation - focus).length();

    // rotation
    if mouse_buttons.pressed(MouseButton::Left) {
        // Mouse motion is one of the few inputs that should not be multiplied by delta time,
        // as we are already receiving the full movement since the last frame was rendered. Multiplying
        // by delta time here would make the movement slower that it should be.
        let delta_pitch = delta.y * 0.002;
        let delta_yaw = delta.x * 0.002;

        // Obtain the existing pitch, yaw, and roll values from the transform.
        let (yaw, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);

        // Establish the new yaw and pitch, preventing the pitch value from exceeding our limits.
        let pitch = (pitch + delta_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);
        let yaw = yaw + delta_yaw;
        camera.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);

        // Adjust the translation to maintain the correct orientation toward the orbit target.
        camera.translation = focus - camera.forward() * orbit_distance;
    }

    // mouse wheel zoom
    for mouse_wheel_event in mouse_wheel_events.read() {
        orbit_distance = (orbit_distance + mouse_wheel_event.y).clamp(0.1, 25.0);

        // Adjust the translation to maintain the correct orientation toward the orbit target.
        camera.translation = focus - camera.forward() * orbit_distance;
    }
}
