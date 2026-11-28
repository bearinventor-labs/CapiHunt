use agb::{
    align_bytes,
    display::{
        Palette16, Rgb15,
        object::{Size, Sprite},
    },
};

agb::include_background_gfx!(
    pub mod world,
    tiles => 16 "assets/world/tileset_01_testing.aseprite"
);

// The source sprite has no animation tags, so expose its single frame directly.
agb::include_aseprite_inner!("assets/player/player_sprite.aseprite");

pub fn player_sprite() -> &'static Sprite {
    &SPRITES[0]
}
