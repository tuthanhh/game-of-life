use crate::game::GameOfLife;
use macroquad::prelude::*;

fn draw_grid(game: &GameOfLife) {
    let cell_width = screen_width() / game.width as f32;
    let cell_height = screen_height() / game.height as f32;
    for x in 0..=game.width {
        draw_line(
            cell_width * x as f32,
            0.0,
            cell_width * x as f32,
            screen_height(),
            1.0,
            DARKGRAY,
        );
    }
    for y in 0..=game.height {
        draw_line(
            0.0,
            cell_height * y as f32,
            screen_width(),
            cell_height * y as f32,
            1.0,
            DARKGRAY,
        );
    }
}

pub fn draw(game: &GameOfLife) {
    clear_background(BLACK);
    for y in 0..game.height {
        for x in 0..game.width {
            let cell = game.get(x, y);
            let color = if cell { GREEN } else { BLACK };
            let cell_width = screen_width() / game.width as f32;
            let cell_height = screen_height() / game.height as f32;
            draw_rectangle(
                x as f32 * cell_width,
                y as f32 * cell_height,
                cell_width,
                cell_height,
                color,
            );
        }
    }
    draw_grid(game);
}
