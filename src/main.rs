mod draw;
mod game;
use draw::draw;
use game::GameOfLife;
use macroquad::prelude::*;
use std::env;

#[macroquad::main("Game of Life")]
async fn main() {
    let args: Vec<String> = env::args().collect();

    let height = args.get(1).map_or(48, |s| s.parse().unwrap_or(48));
    let width = args.get(2).map_or(48, |s| s.parse().unwrap_or(48));
    let update_interval = args.get(3).map_or(100, |s| s.parse().unwrap_or(100));

    let mut last_game_update = std::time::Instant::now();
    let mut game = GameOfLife::new(width, height, vec![false; width * height]);
    let mut is_paused = true;
    let mut generation = 0;
    loop {
        if is_key_pressed(KeyCode::Space) {
            is_paused = !is_paused;
            last_game_update = std::time::Instant::now();
        }
        if is_mouse_button_pressed(MouseButton::Left) && is_paused {
            let (mouse_x, mouse_y) = mouse_position();
            let cell_width = screen_width() / game.width as f32;
            let cell_height = screen_height() / game.height as f32;
            let x = (mouse_x / cell_width) as usize;
            let y = (mouse_y / cell_height) as usize;
            game.flip(x, y);
        }
        if !is_paused && last_game_update.elapsed().as_millis() > update_interval {
            game.update();
            generation += 1;
            last_game_update = std::time::Instant::now();
        }
        draw(&game);
        draw_text(
            &format!("Generation: {}", generation),
            10.0,
            20.0,
            20.0,
            WHITE,
        );
        draw_text(
            &format!("Alive: {}", game.cnt_alive()),
            10.0,
            40.0,
            20.0,
            WHITE,
        );
        if is_paused {
            draw_text("Paused", screen_width() - 60.0, 20.0, 20.0, WHITE);
        }
        next_frame().await;
    }
}
