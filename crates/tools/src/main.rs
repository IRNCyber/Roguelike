use roguelike_core::{Cell, GenerationAlgorithm, generate_map};

fn main() {
    let mut args = std::env::args().skip(1);
    let algorithm = match args.next().as_deref() {
        Some("cave") => GenerationAlgorithm::CellularCave,
        Some("drunkard") => GenerationAlgorithm::DrunkardWalk,
        Some("vault") => GenerationAlgorithm::TempleVault,
        _ => GenerationAlgorithm::BspRooms,
    };
    let seed = args
        .next()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(1);
    let map = generate_map(64, 40, seed, algorithm);
    let floors = map.iter().filter(|(_, cell)| **cell == Cell::Floor).count();
    println!(
        "algorithm={algorithm:?} seed={seed} size={}x{} floor_tiles={floors}",
        map.width(),
        map.height()
    );
    for y in 0..map.height() {
        for x in 0..map.width() {
            let glyph = match map.get(roguelike_core::Point::new(x as i32, y as i32)) {
                Some(Cell::Wall) => '#',
                Some(Cell::Floor) => '.',
                None => ' ',
            };
            print!("{glyph}");
        }
        println!();
    }
}
