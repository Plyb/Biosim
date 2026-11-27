use std::{io, path::{Path, PathBuf}, thread::{self, JoinHandle}};

use bevy::{asset::uuid_handle, render::{render_resource::{AsBindGroup, Buffer}, renderer::{RenderDevice, RenderQueue}}, shader::{Shader, ShaderRef}, sprite_render::{Material2d, Material2dPlugin}};
use bevy_pancam::{PanCam, PanCamPlugin};
use biosim_core::{WORLD_WIDTH, WORLD_WIDTH_MULTIPLER, world::{Cell, WorldMetadata}};
use ndarray::s;

use crate::snapshot_format::{self, SnapshotMetadata};
use crate::world::{new_random, tick_cells};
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
        .init_resource::<SnapshotIndex>()
        .add_systems(Startup, setup)
        .add_systems(Update, (
            update_world,
            save_snapshot_if_needed,
        ));
    }
}

#[derive(Resource)]
struct WorldTickTimer(Timer);

const SNAPSHOT_PATH: &str = "./snapshots";

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<WorldMaterial>>, render_device: Res<RenderDevice>, render_queue: Res<RenderQueue>) {
    commands.spawn(Camera2d)
        .insert(PanCam::default());

    let world_component = WorldComponent::new();

    let compute_shader = BiosimComputeShader::new(WORLD_WIDTH * WORLD_WIDTH, render_device.clone(), render_queue.clone());
    compute_shader.copy_to_buffer(&world_component.cells);

    let world_material = WorldMaterial { buffer: compute_shader.get_cells_buffer() };
    commands.insert_resource(compute_shader);

    commands.spawn((
        Mesh2d(meshes.add(Rectangle::from_size(Vec2 { x: WORLD_WIDTH as f32 * WORLD_WIDTH_MULTIPLER, y: WORLD_WIDTH as f32 }))),
        MeshMaterial2d(materials.add(world_material)),
    )).insert(world_component);


    std::fs::remove_dir_all(SNAPSHOT_PATH).unwrap();
    std::fs::create_dir(SNAPSHOT_PATH).unwrap();

    let mut snapshot_timer = Timer::from_seconds(10.0, TimerMode::Once);
    snapshot_timer.finish();
    commands.insert_resource(SnapshotManager { saving_handle: None, timer: snapshot_timer });
} 

#[derive(Component)]
pub(crate) struct WorldComponent {
    cells: Vec<Cell>,
    pub(crate) metadata: WorldMetadata,
}

impl WorldComponent {
    pub fn new() -> Self {
        Self {
            cells: new_random(),
            metadata: WorldMetadata { generation: 0 }
        }
    }
}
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
    saving_handle: Option<JoinHandle<io::Result<SnapshotRecord>>>,
    timer: Timer,
}

#[derive(Clone, Debug)]
pub(crate) struct SnapshotRecord {
    pub(crate) path: PathBuf,
    pub(crate) metadata: SnapshotMetadata,
}

/// Snapshots that have finished writing to disk, oldest first.
#[derive(Resource, Default)]
pub(crate) struct SnapshotIndex(pub(crate) Vec<SnapshotRecord>);

fn update_world(
    mut tick_timer: ResMut<WorldTickTimer>,
    time: Res<Time>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    world_query: Query<(&mut WorldComponent, &MeshMaterial2d<WorldMaterial>)>,
    mut compute_shader: ResMut<BiosimComputeShader>,
) {
    if !tick_timer.0.tick(time.delta()).just_finished() {
        return;
    }
    
    let _true_update_world_span = info_span!("update_world_past_timer").entered();

    for (mut world_component, mesh_handle) in world_query {
        let Some(mut world_material) = materials.get_mut(mesh_handle.id()) else {
            break;
        };

        let tick_span = info_span!("ticking").entered();

        if cfg!(feature = "cpu") {
            world_component.cells = tick_cells(&world_component.cells);
            compute_shader.copy_to_buffer(&world_component.cells);
        } else {
            update_world_gpu(&mut compute_shader, &mut world_material);
        };
        world_component.metadata = WorldMetadata { generation: world_component.metadata.generation + 1 };

        tick_span.exit();
  }
}

fn update_world_gpu(
    compute_shader: &mut BiosimComputeShader,
    world_material: &mut WorldMaterial,
) {
    compute_shader.dispatch();
    compute_shader.swap_buffers();
    world_material.buffer = compute_shader.get_cells_buffer();

}

fn save_snapshot_if_needed(
   compute_shader: Res<BiosimComputeShader>,
   mut snapshot_manager: ResMut<SnapshotManager>,
   mut snapshot_index: ResMut<SnapshotIndex>,
   world_query: Query<&WorldComponent>,
   time: Res<Time>,
) {
    if snapshot_manager.saving_handle.as_ref().is_some_and(|handle| handle.is_finished()) {
        let handle = snapshot_manager.saving_handle.take().unwrap();
        match handle.join().unwrap() {
            Ok(record) => snapshot_index.0.push(record),
            Err(err) => error!("failed to save snapshot: {err}"),
        }
    }

    if !snapshot_manager.timer.tick(time.delta()).is_finished() {
        return
    }
    if snapshot_manager.saving_handle.is_some() {
        return
    }
    let Ok(world_component) = world_query.single() else {
        return
    };

    // Read back the cells and the generation in the same system so they always describe the same tick.
    let cells = compute_shader.read_back(s![..,..]);
    let metadata = SnapshotMetadata {
        time_ms: time.elapsed().as_millis() as u64,
        generation: world_component.metadata.generation,
    };
    let path = Path::new(SNAPSHOT_PATH).join(metadata.time_ms.to_string());
    let handle = thread::spawn(move || {
        let cells_flat = cells.flatten();
        snapshot_format::write(&path, &metadata, cells_flat.as_slice().unwrap())?;
        Ok(SnapshotRecord { path, metadata })
    });
    snapshot_manager.saving_handle = Some(handle);
    snapshot_manager.timer.reset();
}

