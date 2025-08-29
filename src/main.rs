use macroquad::prelude::*;

const TILE_WIDTH: usize = 32;
const TILE_HEIGHT: usize = 32;

const MAP_WIDTH: usize = 8;
const MAP_HEIGHT: usize = 8;

const TILEMAP: [[u16; MAP_WIDTH]; MAP_HEIGHT] = [
    [1, 1, 1, 1, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 1, 1, 1, 1],
    [1, 1, 0, 0, 0, 0, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 1, 1, 1, 0, 0],
    [0, 1, 1, 1, 0, 0, 0, 1],
];

fn draw(tile_color: Color, is_tile: u16, x_coord: f32, y_coord: f32) {
    if is_tile == 1 {
        draw_rectangle(
            x_coord,
            y_coord,
            TILE_WIDTH as f32,
            TILE_HEIGHT as f32,
            tile_color,
        );
    }
}

fn set_conf() -> Conf {
    Conf {
        window_title: String::from("PONG ULTIMATE BALL OUT"),
        window_width: (TILE_WIDTH * MAP_WIDTH) as i32,
        window_height: (TILE_HEIGHT * MAP_HEIGHT) as i32,
        ..Default::default()
    }
}

#[macroquad::main(set_conf)]
async fn main() {
    loop {
        clear_background(RED);

        for (i, list) in TILEMAP.iter().enumerate() {
            for (j, tile) in list.iter().enumerate() {
                draw(
                    GREEN,
                    *tile,
                    (j * TILE_WIDTH) as f32,
                    (i * TILE_HEIGHT) as f32,
                );
            }
        }

        next_frame().await
    }
}
