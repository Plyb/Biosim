use std::{path::Path, thread::{self, JoinHandle}, vec};

use bevy::{asset::uuid_handle, render::{render_resource::{AsBindGroup, Buffer}, renderer::{RenderDevice, RenderQueue}}, shader::{Shader, ShaderRef}, sprite_render::{Material2d, Material2dPlugin}};
use bevy_pancam::{PanCam, PanCamPlugin};
use biosim_core::{world::Cell, WORLD_WIDTH, WORLD_WIDTH_MULTIPLER};
use bytemuck::cast_slice;
use ndarray::s;

use crate::world::{new_random, tick};
use crate::compute_shader::BiosimComputeShader;
use bevy::prelude::*;


pub struct BiosimPlugin;

const WORLD_SHADER: Handle<Shader> = uuid_handle!("fe94f12e-9c5e-4493-b758-599571ad5e29");

impl Plugin for BiosimPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            WORLD_SHADER.id(),
            Shader::from_spirv(include_bytes!(env!("biosim_rust_shader.spv")).as_slice(), "biosim_rust_shader.spv"),
        ).unwrap();

        app.add_plugins((PanCamPlugin::default(), Material2dPlugin::<WorldMaterial>::default()))
        .insert_resource(WorldTickTimer(Timer::from_seconds(0.5, TimerMode::Repeating)))
        .add_systems(Startup, setup)
        .add_systems(Update, update_world);
    }
}

#[derive(Resource)]
struct WorldTickTimer(Timer);

const SNAPSHOT_PATH: &str = "./snapshots";

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<WorldMaterial>>, render_device: Res<RenderDevice>, render_queue: Res<RenderQueue>) {
    commands.spawn(Camera2d)
        .insert(PanCam::default());

    let cells = new_random();
    let world_component = WorldComponent(cells);

    let compute_shader = BiosimComputeShader::new(WORLD_WIDTH * WORLD_WIDTH, render_device.clone(), render_queue.clone());
    compute_shader.copy_to_buffer(&world_component.0);

    let world_material = WorldMaterial { buffer: compute_shader.get_cells_buffer() };
    commands.insert_resource(compute_shader);

    commands.spawn((
        Mesh2d(meshes.add(Rectangle::from_size(Vec2 { x: WORLD_WIDTH as f32 * WORLD_WIDTH_MULTIPLER, y: WORLD_WIDTH as f32 }))),
        MeshMaterial2d(materials.add(world_material)),
    )).insert(world_component);

    std::fs::remove_dir_all(SNAPSHOT_PATH).unwrap();
    std::fs::create_dir(SNAPSHOT_PATH).unwrap();

    commands.insert_resource(SnapshotManager { saving_handle: None });
} 

#[derive(Component)]
struct WorldComponent(Vec<Cell>);

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct WorldMaterial {
    #[storage(0, read_only, buffer)]
    buffer: Buffer,
}

impl Material2d for WorldMaterial {
    fn fragment_shader() -> ShaderRef {
        WORLD_SHADER.into()
    }
}

#[derive(Resource)]
struct SnapshotManager {
    saving_handle: Option<JoinHandle<()>>
}

fn update_world(
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut timer: ResMut<WorldTickTimer>,
    time: Res<Time>,
    mut world_query: Query<(&mut WorldComponent, &MeshMaterial2d<WorldMaterial>)>,
    mut compute_shader: ResMut<BiosimComputeShader>,
    mut snapshot_manager: ResMut<SnapshotManager>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    let _true_update_world_span = info_span!("update_world_past_timer").entered();

    for (mut world_component, mesh_handle) in &mut world_query {
        let Some(mut world_material) = materials.get_mut(mesh_handle.id()) else {
            break;
        };

        let tick_span = info_span!("ticking").entered();

        if cfg!(feature = "cpu") {
            world_component.0 = tick(&world_component.0);
            compute_shader.copy_to_buffer(&world_component.0);
        } else {
            compute_shader.dispatch();
            compute_shader.swap_buffers();
            world_material.buffer = compute_shader.get_cells_buffer();

            let should_save_snapshot = match &snapshot_manager.saving_handle {
                Some(saving_handle) => saving_handle.is_finished(),
                None => true,
            };
            if should_save_snapshot {
                let cells = compute_shader.read_back(s![..,..]);
                let timestamp = time.elapsed().as_millis();
                let handle = thread::spawn(move || {
                    let cells_flat = cells.flatten();
                    let slice = cells_flat.as_slice().unwrap();
                    let bytes: &[u8] = cast_slice(slice);
                    std::fs::write(Path::new(SNAPSHOT_PATH).join(&timestamp.to_string()), bytes).unwrap();
                });
                snapshot_manager.saving_handle = Some(handle);
            }
            
        };

        tick_span.exit();
  }
}
