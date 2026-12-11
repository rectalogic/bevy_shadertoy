use bevy::prelude::*;
use shadertoy::AppPlugin;

fn main() {
    App::new().add_plugins((DefaultPlugins, AppPlugin)).run();
}
