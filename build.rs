use std::{env, fs, path::PathBuf};

use roxmltree::{Document, Node};

#[allow(dead_code)]
#[path = "src/player.rs"]
mod player;

fn attribute<'a>(node: Node<'a, '_>, name: &str) -> &'a str {
    node.attribute(name)
        .unwrap_or_else(|| panic!("Missing {name} on {}", node.tag_name().name()))
}

fn integer(node: Node<'_, '_>, name: &str) -> u32 {
    attribute(node, name).parse().expect("Expected an integer")
}

fn coordinate(node: Node<'_, '_>, name: &str) -> f64 {
    let value: f64 = attribute(node, name)
        .parse()
        .expect("Expected a coordinate");
    assert!(
        value.is_finite() && (0.0..=240.0).contains(&value),
        "Invalid {name}"
    );
    value
}

fn named<'a>(root: Node<'a, '_>, tag: &str, name: &str) -> Node<'a, 'a> {
    root.children()
        .find(|node| node.has_tag_name(tag) && node.attribute("name") == Some(name))
        .unwrap_or_else(|| panic!("Missing {tag} {name}"))
}

fn main() {
    let path = PathBuf::from("assets")
        .join("world")
        .join("map_01_testing.tmx");
    println!("cargo:rerun-if-changed={}", path.display());
    println!("cargo:rerun-if-changed=src/player.rs");
    let source = fs::read_to_string(path).expect("Cannot read the Tiled map");
    let document = Document::parse(&source).expect("Invalid Tiled XML");
    let map = document.root_element();
    assert_eq!(attribute(map, "orientation"), "orthogonal");
    assert_eq!(attribute(map, "infinite"), "0");
    assert_eq!((integer(map, "width"), integer(map, "height")), (30, 20));
    assert_eq!(
        (integer(map, "tilewidth"), integer(map, "tileheight")),
        (8, 8)
    );

    let tilesets: Vec<_> = map
        .children()
        .filter(|node| node.has_tag_name("tileset"))
        .collect();
    assert_eq!(tilesets.len(), 1, "Only one embedded tileset is supported");
    let tileset = tilesets[0];
    assert_eq!(integer(tileset, "firstgid"), 1);
    assert_eq!(integer(tileset, "tilecount"), 4);
    assert_eq!(integer(tileset, "columns"), 2);
    assert_eq!(
        (
            integer(tileset, "tilewidth"),
            integer(tileset, "tileheight")
        ),
        (8, 8)
    );
    let image = tileset
        .children()
        .find(|node| node.has_tag_name("image"))
        .expect("Missing tileset image");
    assert_eq!(attribute(image, "source"), "tileset_01_testing.aseprite");

    let mut layers = Vec::new();
    for name in ["Background", "Ground", "Buildings"] {
        let layer = named(map, "layer", name);
        assert_eq!(
            (integer(layer, "width"), integer(layer, "height")),
            (30, 20)
        );
        assert!(
            layer.attribute("visible") != Some("0"),
            "Required layer is hidden"
        );
        assert_eq!(layer.attribute("opacity").unwrap_or("1"), "1");
        for offset in ["offsetx", "offsety", "x", "y"] {
            assert_eq!(
                layer.attribute(offset).unwrap_or("0"),
                "0",
                "Layer offsets are unsupported"
            );
        }
        let data = layer
            .children()
            .find(|node| node.has_tag_name("data"))
            .expect("Missing tile data");
        assert_eq!(attribute(data, "encoding"), "csv");
        let tiles: Vec<u16> = data
            .text()
            .expect("Empty tile data")
            .split(',')
            .map(|value| {
                value
                    .trim()
                    .parse()
                    .expect("Invalid or unsupported tile GID")
            })
            .collect();
        assert_eq!(tiles.len(), 600, "Each layer must contain 600 tiles");
        assert!(
            tiles.iter().all(|&tile| tile <= 4),
            "Unknown or flipped tile GID"
        );
        layers.push(tiles);
    }

    let collision_group = named(map, "objectgroup", "Collision_Buildings");
    let mut collisions = Vec::new();
    for object in collision_group
        .children()
        .filter(|node| node.has_tag_name("object"))
    {
        assert!(
            !object.children().any(|node| matches!(
                node.tag_name().name(),
                "ellipse" | "polygon" | "polyline" | "point"
            )),
            "Collisions must be rectangles"
        );
        assert_eq!(
            object.attribute("rotation").unwrap_or("0"),
            "0",
            "Rotated collisions are unsupported"
        );
        let x = coordinate(object, "x");
        let y = coordinate(object, "y");
        let width = coordinate(object, "width");
        let height = coordinate(object, "height");
        assert!(
            width > 0.0 && height > 0.0,
            "Collision rectangles must have positive size"
        );
        // Round outwards so fractional Tiled bounds never leave a collision gap.
        let left = x.floor() as i32;
        let top = y.floor() as i32;
        collisions.push(player::Rect {
            x: left,
            y: top,
            width: (x + width).ceil() as i32 - left,
            height: (y + height).ceil() as i32 - top,
        });
    }

    let spawn_group = named(map, "objectgroup", "Player_Spawn");
    let spawns: Vec<_> = spawn_group
        .children()
        .filter(|node| node.has_tag_name("object") && node.attribute("name") == Some("Player"))
        .collect();
    assert_eq!(spawns.len(), 1, "Expected exactly one Player spawn");
    assert!(
        spawns[0].children().any(|node| node.has_tag_name("point")),
        "Player spawn must be a point"
    );
    let spawn = (
        coordinate(spawns[0], "x").round() as i32,
        coordinate(spawns[0], "y").round() as i32,
    );
    assert!(
        player::Player::can_occupy(spawn.0, spawn.1, &collisions),
        "Player spawn is blocked or outside the screen"
    );

    let output = format!(
        "pub const LAYERS: [[u16; 600]; 3] = {layers:?};\npub const COLLISIONS: &[Rect] = &{collisions:?};\npub const SPAWN: (i32, i32) = {spawn:?};\n"
    );
    let output_path =
        PathBuf::from(env::var_os("OUT_DIR").expect("Missing OUT_DIR")).join("world.rs");
    fs::write(output_path, output).expect("Cannot write generated map");
}
