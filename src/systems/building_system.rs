use bevy::{prelude::*, window::PrimaryWindow};

use crate::resources::world::*;

fn mouse_tile(
    window_query: &Query<&Window, With<PrimaryWindow>>,
    camera_query: &Query<(&Camera, &GlobalTransform)>,
) -> Option<UVec2> {
    let window = match window_query.single() {
        Ok(window) => window,
        Err(_) => return None,
    };
    let (camera, camera_transform) = match camera_query.single() {
        Ok((camera, camera_transform)) => (camera, camera_transform),
        Err(_) => return None,
    };
    if let Some(screen_pos) = window.cursor_position()
        && let Ok(mut mouse) = camera.viewport_to_world_2d(camera_transform, screen_pos)
    {
        if mouse.x >= 0.0 && mouse.y >= 0.0 {
            mouse = (mouse / TILE_SIZE).floor();
            return Some(UVec2::new(mouse.x as u32, mouse.y as u32));
        }
    }
    None
}

fn select_building(button_input: &Res<ButtonInput<KeyCode>>, builder_context: &mut BuilderContext) {
    if button_input.just_pressed(KeyCode::Digit0) {
        builder_context.building = None;
    }
    if button_input.just_pressed(KeyCode::Digit1) {
        builder_context.building = Some(Building::Assembler);
    }
    if button_input.just_pressed(KeyCode::Digit2) {
        builder_context.building = Some(Building::Conveyor);
    }
}

pub fn building_system(
    window_query: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    button_input: Res<ButtonInput<KeyCode>>,
    mut builder_context: ResMut<BuilderContext>,
    mut map_data: ResMut<MapData>,
) {
    let mouse_pos = match mouse_tile(&window_query, &camera_query) {
        Some(pos) => pos,
        None => return,
    };

    select_building(&button_input, &mut builder_context);

    if mouse_input.just_pressed(MouseButton::Left)
        && let Some(building) = builder_context.building
    {
        // Check for any of the tiles in the building's footprint is occupied
        let mut occupied = false;
        let footprint = building.footprint_with_direction(builder_context.direction);
        for x in 0..footprint.x {
            for y in 0..footprint.y {
                if let Some(_) = map_data.get_tile(mouse_pos + UVec2::new(x, y)) {
                    occupied = true;
                    break;
                }
            }
        }
        if !occupied {
            for x in 0..footprint.x {
                for y in 0..footprint.y {
                    map_data.set_tile(
                        mouse_pos + UVec2::new(x, y),
                        Some(TileData {
                            direction: builder_context.direction,
                            building: building,
                            origin: mouse_pos,
                        }),
                    );
                }
            }
        }
    }
    if mouse_input.just_pressed(MouseButton::Right)
        && let Some(tile) = map_data.get_tile(mouse_pos)
    {
        let footprint = tile.building.footprint_with_direction(tile.direction);
        for x in 0..footprint.x {
            for y in 0..footprint.y {
                map_data.set_tile(tile.origin + UVec2::new(x, y), None);
            }
        }
    }
}
