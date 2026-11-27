// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use bevy::{picking::cursor::CursorIconPlugin, prelude::*};

use biosim_plugin::BiosimPlugin;

mod world;
mod biosim_plugin;
mod compute_shader;
mod ui;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, CursorIconPlugin, BiosimPlugin))
        .run();
}

