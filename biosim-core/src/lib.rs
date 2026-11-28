#![no_std]

pub mod world;
pub mod util;
pub mod hex_grid;

pub const WORLD_WIDTH: usize = 128;
#[cfg(feature = "rect_grid")]
pub const MESH_WIDTH: f32 = WORLD_WIDTH as f32;
#[cfg(feature = "rect_grid")]
pub const MESH_HEIGHT: f32 = WORLD_WIDTH as f32;

// Each row shifts right half a hex, so the last row ends half a hex short of 1.5 * width.
#[cfg(not(feature = "rect_grid"))]
pub const MESH_WIDTH: f32 = 1.5 * WORLD_WIDTH as f32 - 0.5;
// The lower tips of the bottom row hang half a side length below its bounding boxes.
#[cfg(not(feature = "rect_grid"))]
pub const MESH_HEIGHT: f32 = WORLD_WIDTH as f32 * hex_grid::BOX_HEIGHT + 0.5 * hex_grid::SIDE_LENGTH;
