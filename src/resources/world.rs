use bevy::prelude::*;

pub const TILE_SIZE: f32 = 32.0;

#[derive(Clone, Copy)]
pub enum Building {
    Assembler,
    Conveyor,
}

#[derive(Clone, Copy)]
pub enum BuildingDirection {
    North,
    South,
    East,
    West,
}

#[derive(Clone, Copy)]
pub struct TileData {
    pub direction: BuildingDirection,
    pub building: Building,
    pub origin: UVec2,
}

#[derive(Resource)]
pub struct BuilderContext {
    pub building: Option<Building>,
    pub direction: BuildingDirection,
}

#[derive(Resource)]
pub struct MapData {
    pub width: u32,
    pub tiles: Vec<Option<TileData>>,
}

impl Building {
    pub fn footprint(&self) -> UVec2 {
        match self {
            Building::Assembler => UVec2::splat(3),
            Building::Conveyor => UVec2::splat(1),
        }
    }

    pub fn footprint_with_direction(&self, direction: BuildingDirection) -> UVec2 {
        let footprint = self.footprint();
        match direction {
            BuildingDirection::North | BuildingDirection::South => footprint,
            BuildingDirection::East | BuildingDirection::West => {
                UVec2::new(footprint.y, footprint.x)
            }
        }
    }
}

impl MapData {
    pub fn new(size: UVec2) -> Self {
        let tiles = vec![None; size.element_product() as usize];
        MapData {
            width: size.x,
            tiles: tiles,
        }
    }

    pub fn set_tile(&mut self, pos: UVec2, tile_data: Option<TileData>) {
        self.tiles[(self.width * pos.y + pos.x) as usize] = tile_data;
    }

    pub fn get_tile(&self, pos: UVec2) -> Option<TileData> {
        self.tiles[(self.width * pos.y + pos.x) as usize]
    }
}
