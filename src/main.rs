use rand::seq::SliceRandom;
use std::collections::{HashMap, HashSet};
use std::{fs, i32};
mod render;
use gif::{Encoder, Frame, Repeat};
use render::{TileSet, render_grid};
use std::fs::File;

struct Config {
    edges: HashMap<String, [String; 4]>,
    weights: HashMap<String, u32>,
}
const WIDTH: i32 = 20;
const HEIGHT: i32 = 20;
const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)]; // up, right, down, left

fn main() {
    let scale = 3;
    let tile_size = 9;
    let config = load_config("config.json");
    let tileset = TileSet::load_from_dir("img", tile_size).expect("Failed to load tileset");
    let gif_file = File::create("output.gif").expect("Failed to create gif file");
    let gif_width = (WIDTH * tile_size as i32 * scale) as u16;
    let gif_height = (HEIGHT * tile_size as i32 * scale) as u16;
    let mut encoder = Encoder::new(gif_file, gif_width, gif_height, &[]).unwrap();
    encoder.set_repeat(Repeat::Infinite).unwrap();

    let mut grid: HashMap<(i32, i32), String> = HashMap::new();
    grid.insert((WIDTH / 2, HEIGHT / 2), "+".to_string());

    let mut candidates: HashSet<(i32, i32)> = HashSet::new();
    for (neighbour, _) in get_neighbours((WIDTH / 2, HEIGHT / 2)) {
        candidates.insert(neighbour);
    }

    while candidates.len() > 0 {
        let mut lowest_entropy = usize::MAX;
        let mut lowest: Vec<((i32, i32), Vec<String>)> = Vec::new();

        for candidate in &candidates {
            let states: Vec<String> = possible_states(*candidate, &grid, &config.edges)
                .into_iter()
                .collect();

            if states.is_empty() {
                continue;
            }

            let entropy = states.len();

            if entropy < lowest_entropy {
                lowest_entropy = entropy;
                lowest = vec![(*candidate, states)];
            } else if entropy == lowest_entropy {
                lowest.push((*candidate, states));
            }
        }

        if lowest.len() == 0 {
            break;
        }

        let (point, states) = lowest.choose(&mut rand::thread_rng()).unwrap();

        let state = states
            .choose_weighted(&mut rand::thread_rng(), |s| {
                *config.weights.get(s).unwrap_or(&1)
            })
            .unwrap();

        grid.insert(*point, state.clone());
        candidates.remove(point);

        for (neigbour, _) in get_neighbours(*point) {
            if grid.contains_key(&neigbour) {
                continue;
            }
            candidates.insert(neigbour);
        }

        let img = render_grid(&grid, &tileset, WIDTH, HEIGHT, scale as u32);
        let mut raw = img.into_raw();
        let frame = Frame::from_rgba_speed(gif_width, gif_height, &mut raw, 20);
        encoder.write_frame(&frame).unwrap();
    }

    print_grid(&grid);
}

fn print_grid(grid: &HashMap<(i32, i32), String>) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            match grid.get(&(x, y)) {
                Some(tile) => print!("{}", tile),
                None => print!(" "),
            }
        }
        println!();
    }
    println!();
}

fn possible_states(
    point: (i32, i32),
    grid: &HashMap<(i32, i32), String>,
    edges: &HashMap<String, [String; 4]>,
) -> HashSet<String> {
    let mut possible_nodes: HashSet<String> = edges.keys().cloned().collect();

    for (neighbour, dir) in get_neighbours(point) {
        if let Some(neighbour_tile) = grid.get(&neighbour) {
            let opposite_dir = (dir + 2) % 4;
            let neighbour_edge = &edges[neighbour_tile][opposite_dir];
            let reversed_edge: String = neighbour_edge.chars().rev().collect();

            possible_nodes.retain(|tile| {
                let tile_edge = &edges[tile][dir];
                !tile_edge.is_empty() && *tile_edge == reversed_edge
            });
        }
    }

    possible_nodes
}

fn get_neighbours(point: (i32, i32)) -> Vec<((i32, i32), usize)> {
    let mut neighbours: Vec<((i32, i32), usize)> = vec![];
    for (dir, (xp, yp)) in DIRS.iter().enumerate() {
        let test_point = (point.0 + xp, point.1 + yp);
        if test_point.0 < 0
            || test_point.1 < 0
            || test_point.0 > WIDTH - 1
            || test_point.1 > HEIGHT - 1
        {
            continue;
        }
        neighbours.push((test_point, dir));
    }
    return neighbours;
}

fn load_config(path: &str) -> Config {
    let content = fs::read_to_string(path).expect("Failed to read config file");
    let json: serde_json::Value = serde_json::from_str(&content).expect("Failed to parse JSON");

    let edges_json: HashMap<String, Vec<String>> =
        serde_json::from_value(json["edges"].clone()).expect("Failed to parse edges");

    let weights: HashMap<String, u32> =
        serde_json::from_value(json["weights"].clone()).expect("Failed to parse weights");

    let edges = edges_json
        .into_iter()
        .map(|(key, directions)| {
            let arr: [String; 4] = directions
                .try_into()
                .expect("Expected exactly 4 directions");
            (key, arr)
        })
        .collect();

    Config { edges, weights }
}
