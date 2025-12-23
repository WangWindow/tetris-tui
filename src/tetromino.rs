#[derive(Clone, Copy)]
pub enum TetrominoType {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

pub type Shape = [[u8; 4]; 4];

#[derive(Clone)]
pub struct Tetromino {
    pub shape: Shape,
    pub x: isize,
    pub y: isize,
}

impl Tetromino {
    pub fn new(kind: TetrominoType) -> Self {
        let shape = match kind {
            TetrominoType::I => [[0, 0, 0, 0], [1, 1, 1, 1], [0, 0, 0, 0], [0, 0, 0, 0]],
            TetrominoType::O => [[0, 1, 1, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            TetrominoType::T => [[0, 1, 0, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            TetrominoType::S => [[0, 1, 1, 0], [1, 1, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            TetrominoType::Z => [[1, 1, 0, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            TetrominoType::J => [[1, 0, 0, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            TetrominoType::L => [[0, 0, 1, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
        };
        Self {
            shape,
            x: 3,
            y: 0,
        }
    }

    pub fn rotate(&mut self) {
        let mut new_shape = [[0u8; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                new_shape[j][3 - i] = self.shape[i][j];
            }
        }
        self.shape = new_shape;
    }
}
