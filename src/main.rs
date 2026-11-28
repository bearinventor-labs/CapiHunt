// Games made using `agb` are no_std which means you don't have access to the standard
// rust library. This is because the game boy advance doesn't have an operating
// system, so most of the content of the standard library doesn't apply.
#![no_std]
// `agb` defines its own `main` function, so you must declare your game's main function
// using the #[agb::entry] proc macro. Failing to do so will cause failure in linking
// which won't be a particularly clear error message.
#![no_main]
// This is required to allow writing tests
#![cfg_attr(test, feature(custom_test_frameworks))]
#![cfg_attr(test, reexport_test_harness_main = "test_main")]
#![cfg_attr(test, test_runner(agb::test_runner::test_runner))]

// By default no_std crates don't get alloc, so you won't be able to use things like Vec
// until you declare the extern crate. `agb` provides an allocator so it will all work
extern crate alloc;

mod assets;
mod game;
mod player;

// The main function must take 1 arguments and never returns, and must be marked with
// the #[agb::entry] macro.
#[agb::entry]
fn main(mut gba: agb::Gba) -> ! {
    let mut graphics = gba.graphics.get();
    graphics.set_background_palettes(assets::world::PALETTES);
    let backgrounds = game::backgrounds();
    let mut player = player::Player::new(game::SPAWN);
    let mut sprite = agb::display::object::Object::new(assets::player_sprite());
    sprite.set_priority(agb::display::Priority::P0);
    let mut input = agb::input::ButtonController::new();

    loop {
        input.update();
        player.update(input.x_tri() as i32, input.y_tri() as i32, game::COLLISIONS);
        sprite.set_pos((player.x, player.y));

        let mut frame = graphics.frame();
        for background in &backgrounds {
            background.show(&mut frame);
        }
        sprite.show(&mut frame);
        frame.commit();
    }
}
