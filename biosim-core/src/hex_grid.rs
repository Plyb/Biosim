use libm::floorf;

use crate::{util::DOption, world::WorldCoord, MESH_HEIGHT, MESH_WIDTH, WORLD_WIDTH};

// World units are hexagon widths (edge to edge).
const SQRT_3: f32 = 1.732_050_8;
pub const SIDE_LENGTH: f32 = 1.0 / SQRT_3;
pub const BOX_HEIGHT: f32 = 1.5 * SIDE_LENGTH;

pub fn uv_to_hexel_coord(u: f32, v: f32) -> DOption<WorldCoord> {
    let x = u * MESH_WIDTH;
    let y = v * MESH_HEIGHT - 0.5 * SIDE_LENGTH;

    let box_y = y / BOX_HEIGHT;
    let row = floorf(box_y);
    let box_x = x - 0.5 * row;
    let column = floorf(box_x);

    // Fractions within the box; the upper side vertices sit 2/3 of the way up.
    let frac_x = box_x - column;
    let frac_y = box_y - row;
    let upper_left_edge_y = 2.0 / 3.0 + (2.0 / 3.0) * frac_x;
    let upper_right_edge_y = 4.0 / 3.0 - (2.0 / 3.0) * frac_x;

    let mut hexel_x = column as i32;
    let mut hexel_y = row as i32;
    if frac_y > upper_left_edge_y {
        hexel_x -= 1;
        hexel_y += 1;
    } else if frac_y > upper_right_edge_y {
        hexel_y += 1;
    }

    let width = WORLD_WIDTH as i32;
    if hexel_x < 0 || hexel_y < 0 || hexel_x >= width || hexel_y >= width {
        DOption::none()
    } else {
        DOption::some(WorldCoord { x: hexel_x as usize, y: hexel_y as usize })
    }
}

pub fn uv_to_rect_grid_coord(u: f32, v: f32) -> WorldCoord {
    let x = (u * WORLD_WIDTH as f32).clamp(0.0, WORLD_WIDTH as f32 - 1.0) as usize;
    let y = (v * WORLD_WIDTH as f32).clamp(0.0, WORLD_WIDTH as f32 - 1.0) as usize;
    WorldCoord { x, y }
}

pub fn world_space_to_uv(x: f32, y: f32) -> (f32, f32) {
    ((x + MESH_WIDTH * 0.5) / MESH_WIDTH, (y + MESH_HEIGHT * 0.5) / MESH_HEIGHT)
}
