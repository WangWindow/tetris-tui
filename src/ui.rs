use crate::game::Game;
use ratatui::{
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use ratatui::prelude::*;

pub fn draw_ui(game: &Game, f: &mut Frame) {
    let size = f.area();
    let block = Block::default().title("Tetris").borders(Borders::ALL);
    f.render_widget(block, size);

    // 计算内部区域，留出边框
    let inner = size.inner(ratatui::layout::Margin {
        vertical: 1,
        horizontal: 1,
    });

    let board = &game.board;
    let width = game.config.width;
    let height = game.config.height;
    let mut lines = Vec::new();
    for y in 0..height {
        let mut line = String::new();
        for x in 0..width {
            let mut ch = if board[y][x] != 0 { "██" } else { "  " };
            // 当前方块覆盖
            for i in 0..4 {
                for j in 0..4 {
                    let cx = game.current.x + j as isize;
                    let cy = game.current.y + i as isize;
                    if cx == x as isize && cy == y as isize && game.current.shape[i][j] != 0 {
                        ch = "▓▓";
                    }
                }
            }
            line.push_str(ch);
        }
        lines.push(Line::from(Span::raw(line)));
    }
    let para = Paragraph::new(lines).block(Block::default().borders(Borders::NONE));
    f.render_widget(para, inner);
}
