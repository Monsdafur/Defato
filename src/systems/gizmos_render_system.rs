use bevy::prelude::*;

use crate::resources::world::*;

fn draw_grid_gizmos(gizmos: &mut Gizmos, min: UVec2, max: UVec2) {
    gizmos
        .grid_2d(
            Isometry2d::from_xy(
                ((max.x - min.x) / 2) as f32 * TILE_SIZE,
                ((max.y - min.y) / 2) as f32 * TILE_SIZE,
            ),
            max - min,
            Vec2::splat(TILE_SIZE),
            Color::srgba_u8(255, 255, 255, 63),
        )
        .outer_edges();
}

pub fn draw_gizmos(mut gizmos: Gizmos, map_data: Res<MapData>) {
    draw_grid_gizmos(&mut gizmos, UVec2::splat(0), UVec2::splat(32));

    for (i, tile) in map_data.tiles.iter().enumerate() {
        if let Some(_) = tile {
            let x = (i as u32 % map_data.width) as f32 * TILE_SIZE;
            let y = (i as u32 / map_data.width + 1) as f32 * TILE_SIZE;
            gizmos.text_2d(
                Isometry2d::from_xy(x, y),
                format!("({}, {})", x / TILE_SIZE, y / TILE_SIZE).as_str(),
                4.0,
                Vec2::new(-0.5, 0.5),
                Color::srgb_u8(255, 255, 255),
            );
        }
    }
}
