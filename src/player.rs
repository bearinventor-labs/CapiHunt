pub const WIDTH: i32 = 8;
pub const HEIGHT: i32 = 16;
const SCREEN_WIDTH: i32 = 240;
const SCREEN_HEIGHT: i32 = 160;

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    fn overlaps(self, other: Self) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
}

pub struct Player {
    pub x: i32,
    pub y: i32,
}

impl Player {
    pub fn new(position: (i32, i32)) -> Self {
        Self {
            x: position.0,
            y: position.1,
        }
    }

    pub fn can_occupy(x: i32, y: i32, collisions: &[Rect]) -> bool {
        let bounds = Rect {
            x,
            y,
            width: WIDTH,
            height: HEIGHT,
        };
        x >= 0
            && y >= 0
            && x + WIDTH <= SCREEN_WIDTH
            && y + HEIGHT <= SCREEN_HEIGHT
            && !collisions
                .iter()
                .any(|&collision| bounds.overlaps(collision))
    }

    pub fn update(&mut self, horizontal: i32, vertical: i32, collisions: &[Rect]) {
        // Keep movement cardinal; horizontal wins when both axes are held.
        let (dx, dy) = if horizontal != 0 {
            (horizontal.signum(), 0)
        } else {
            (0, vertical.signum())
        };
        let (x, y) = (self.x + dx, self.y + dy);
        if Self::can_occupy(x, y, collisions) {
            self.x = x;
            self.y = y;
        }
    }
}

#[cfg(all(test, not(target_arch = "arm")))]
mod tests {
    use super::*;

    #[test]
    fn moves_one_pixel_in_each_direction_and_stops_when_released() {
        let mut player = Player::new((100, 80));
        for (dx, dy, expected) in [
            (1, 0, (101, 80)),
            (0, 1, (101, 81)),
            (-1, 0, (100, 81)),
            (0, -1, (100, 80)),
            (0, 0, (100, 80)),
        ] {
            player.update(dx, dy, &[]);
            assert_eq!((player.x, player.y), expected);
        }
        player.update(1, 1, &[]);
        assert_eq!((player.x, player.y), (101, 80));
    }

    #[test]
    fn keeps_the_whole_sprite_inside_all_screen_edges() {
        for (position, direction) in [
            ((0, 40), (-1, 0)),
            ((232, 40), (1, 0)),
            ((100, 0), (0, -1)),
            ((100, 144), (0, 1)),
        ] {
            let mut player = Player::new(position);
            player.update(direction.0, direction.1, &[]);
            assert_eq!((player.x, player.y), position);
        }
    }

    #[test]
    fn blocks_buildings_from_all_sides_but_allows_edge_contact_and_sliding() {
        let collisions = [Rect {
            x: 48,
            y: 31,
            width: 16,
            height: 9,
        }];
        for (position, direction) in [
            ((40, 32), (1, 0)),
            ((64, 32), (-1, 0)),
            ((50, 15), (0, 1)),
            ((50, 40), (0, -1)),
        ] {
            let mut player = Player::new(position);
            assert!(Player::can_occupy(player.x, player.y, &collisions));
            player.update(direction.0, direction.1, &collisions);
            assert_eq!((player.x, player.y), position);
        }
        let mut player = Player::new((40, 32));
        player.update(0, 1, &collisions);
        assert_eq!((player.x, player.y), (40, 33));
        assert!(Player::can_occupy(40, 15, &collisions));
    }
}
