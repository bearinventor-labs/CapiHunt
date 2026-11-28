use agb::display::{
    Priority,
    tiled::{RegularBackground, RegularBackgroundSize, TileFormat},
};

use crate::{assets, player::Rect};

include!(concat!(env!("OUT_DIR"), "/world.rs"));

pub fn backgrounds() -> [RegularBackground; 3] {
    [(0, Priority::P3), (1, Priority::P2), (2, Priority::P1)].map(|(index, priority)| {
        let mut background = RegularBackground::new(
            priority,
            RegularBackgroundSize::Background32x32,
            TileFormat::FourBpp,
        );
        for (position, &gid) in LAYERS[index].iter().enumerate() {
            if gid != 0 {
                background.set_tile(
                    ((position % 30) as i32, (position / 30) as i32),
                    &assets::world::tiles.tiles,
                    assets::world::tiles.tile_settings[usize::from(gid - 1)],
                );
            }
        }
        background
    })
}
