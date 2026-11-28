# INTENT

## [Unreleased]

### Overall Mission
Create a working GameBoy Advance Game in the coding language, Rust. 

### Goals
Create the basic gameplay of moving a simple sprite across the map/screen with basic collisions. 

### Assets
- Player: player_sprite.aseprite
    specs:
        - 8x16
        - 4-bit color (Indexed)
    animations:
        - none so far

- World: map_01_testing.tmx
    specs:
        - tilesize: 8x8 
        - tile color: 4-bit color (Indexed)
        - canvas size: 30x20 tiles (240x160)
    layers:
        - Tile Layer: Background
        - Tile Layer: Ground
        - Tile Layer: Buildings
        - Object Layer: Collision_Buildings
        - Object Layer: Player_Spawn

### Structure
- main.rs
    - player.rs: Manages player movement, mechanics, scoring, and animations
    - game.rs: Manage other game elements
    - npc.rs: Manages any and all NPCs and enemies 
    - manage.rs: Manages all other functions NOT gameplay to the game such as:
        title, saving, credits, options