use crate::config::Config;
use crate::tetromino::{Tetromino, TetrominoType};
use crossterm::event::{KeyCode, KeyEvent};

pub struct Game {
    pub board: Vec<Vec<u8>>,
    pub current: Tetromino,
    pub config: Config,
    pub game_over: bool,
}

impl Game {
    pub fn new(config: Config) -> Self {
        let board = vec![vec![0; config.width]; config.height];
        let current = Tetromino::new(TetrominoType::I);
        Self {
            board,
            current,
            config,
            game_over: false,
        }
    }

    pub fn tick(&mut self) {
        if self.game_over {
            return;
        }
        if !self.try_move(0, 1) {
            self.merge();
            self.clear_lines();
            self.spawn_new();
            if !self.is_valid_position(self.current.x, self.current.y) {
                self.game_over = true;
            }
        }
    }

    pub fn handle_event(&mut self, event: KeyEvent) {
        if self.game_over {
            return;
        }
        match event.code {
            KeyCode::Left => {
                self.try_move(-1, 0);
            }
            KeyCode::Right => {
                self.try_move(1, 0);
            }
            KeyCode::Down => {
                self.try_move(0, 1);
            }
            KeyCode::Up => {
                self.try_rotate();
            }
            KeyCode::Char('q') => {
                self.game_over = true;
            }
            _ => {}
        }
    }

    fn try_move(&mut self, dx: isize, dy: isize) -> bool {
        let new_x = self.current.x + dx;
        let new_y = self.current.y + dy;
        if self.is_valid_position(new_x, new_y) {
            self.current.x = new_x;
            self.current.y = new_y;
            true
        } else {
            false
        }
    }

    fn try_rotate(&mut self) {
        let mut test = self.current.clone();
        test.rotate();
        if self.is_valid_position(test.x, test.y) {
            self.current = test;
        }
    }

    fn is_valid_position(&self, x: isize, y: isize) -> bool {
        for i in 0..4 {
            for j in 0..4 {
                if self.current.shape[i][j] == 0 {
                    continue;
                }
                let nx = x + j as isize;
                let ny = y + i as isize;
                if nx < 0
                    || nx >= self.config.width as isize
                    || ny < 0
                    || ny >= self.config.height as isize
                {
                    return false;
                }
                if self.board[ny as usize][nx as usize] != 0 {
                    return false;
                }
            }
        }
        true
    }

    fn merge(&mut self) {
        for i in 0..4 {
            for j in 0..4 {
                if self.current.shape[i][j] != 0 {
                    let nx = self.current.x + j as isize;
                    let ny = self.current.y + i as isize;
                    if nx >= 0
                        && nx < self.config.width as isize
                        && ny >= 0
                        && ny < self.config.height as isize
                    {
                        self.board[ny as usize][nx as usize] = self.current.shape[i][j];
                    }
                }
            }
        }
    }

    fn clear_lines(&mut self) {
        self.board.retain(|row| row.iter().any(|&cell| cell == 0));
        while self.board.len() < self.config.height {
            self.board.insert(0, vec![0; self.config.width]);
        }
    }

    fn spawn_new(&mut self) {
        use rand::Rng;
        let kind = match rand::rng().random_range(0..7) {
            0 => TetrominoType::I,
            1 => TetrominoType::O,
            2 => TetrominoType::T,
            3 => TetrominoType::S,
            4 => TetrominoType::Z,
            5 => TetrominoType::J,
            _ => TetrominoType::L,
        };
        self.current = Tetromino::new(kind);
        self.current.x = (self.config.width / 2 - 2) as isize;
        self.current.y = 0;
    }
}
