use bevy::{
    prelude::*,
    window::{PresentMode, WindowResolution},
};

mod components;
mod resources;
mod systems;

use resources::world::*;

use components::player_controller::*;

use systems::building_system::*;
use systems::gizmos_render_system::*;
use systems::player_controller_system::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Defacto".into(),
                resolution: WindowResolution::new(800, 600),
                present_mode: PresentMode::Fifo,
                resizable: false,
                ..Default::default()
            }),
            ..Default::default()
        }))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                player_controller_system,
                building_system,
                draw_gizmos.after(player_controller_system),
            ),
        )
        .insert_resource(MapData::new(UVec2::new(100, 100)))
        .insert_resource(BuilderContext {
            building: None,
            direction: BuildingDirection::North,
        })
        .run();
}

fn setup(mut commands: Commands, _: Res<AssetServer>) {
    let mut camera = commands.spawn(Camera2d);
    camera.insert(PlayerController { speed: 96.0 });
}
