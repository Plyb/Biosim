// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use bevy::prelude::*;

use biosim_plugin::BiosimPlugin;
use ui::BiosimUiPlugin;

mod world;
mod biosim_plugin;
mod compute_shader;
mod snapshot_format;
mod ui;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, BiosimPlugin, BiosimUiPlugin))
        .run();
}

