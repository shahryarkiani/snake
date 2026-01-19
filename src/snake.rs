use std::collections::VecDeque;

pub enum GameStatus {
    PLAYING,
    OVER,
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum Direction {
    UP,
    DOWN,
    RIGHT,
    LEFT,
}

pub struct SnakeGame {
    width: i32,
    height: i32,
    snake_dir: Direction,
    snake_queue: VecDeque<(i32, i32)>,
    fruit_x: i32,
    fruit_y: i32,
}

impl SnakeGame {
    pub fn new(width: i32, height: i32) -> Self {
        let mut initial_positions: VecDeque<(i32, i32)> = VecDeque::default();
        initial_positions.push_back((0,0));
        initial_positions.push_back((1,0));

        Self {
            width,
            height,
            snake_dir: Direction::RIGHT,
            snake_queue: initial_positions,
            fruit_x: 10,
            fruit_y: 10,
        }
    }

    // snake position is an ordered list of where the snake is
    // [0, 0] [0, 1]: headIdx = 1, len = 2
    // [0, 0] [0, 1], [0, 2]: headIdx = 2, len = 3

    // The tail of the snake is at (headIdx + 1) % len

    pub fn update(&mut self, mut dir: Direction) -> GameStatus {
        let (cur_x, cur_y) = unsafe { self.snake_queue.back().unwrap_unchecked().clone() };

        // Can't move in the exact opposite direction of where the snake is going
        if self.is_opposite_direction(dir) {
            dir = self.snake_dir;
        } else {
            self.snake_dir = dir;
        }

        let (next_x, next_y) = match dir {
            Direction::UP => (cur_x, cur_y + 1),
            Direction::DOWN => (cur_x, cur_y - 1),
            Direction::RIGHT => (cur_x + 1, cur_y),
            Direction::LEFT => (cur_x - 1, cur_y),
        };

        if !self.is_in_bounds(next_x, next_y) {
            return GameStatus::OVER;
        }

        if (next_x, next_y) != (self.fruit_x, self.fruit_y) {
            self.snake_queue.pop_front();

            if self.is_in_snake(next_x, next_y) {
                return GameStatus::OVER;
            }
        }
        self.snake_queue.push_back((next_x, next_y));

        return GameStatus::PLAYING;
    }

    fn is_in_bounds(&self, x: i32, y: i32) -> bool {
        return x >= 0 && x < self.width && y >= 0 && y < self.height;
    }

    fn is_opposite_direction(&self, dir: Direction) -> bool {
        return self.snake_dir == Direction::UP && dir == Direction::DOWN
            || self.snake_dir == Direction::RIGHT && dir == Direction::LEFT
            || self.snake_dir == Direction::DOWN && dir == Direction::UP
            || self.snake_dir == Direction::LEFT && dir == Direction::RIGHT;
    }

    fn is_in_snake(&self, x: i32, y: i32) -> bool {

        for &(snake_x, snake_y) in &self.snake_queue {
            if (x, y) == (snake_x, snake_y) {
                return true;
            }
        }

        return false;
    }

    pub fn width(&self) -> i32 {
        return self.width;
    }
    
    pub fn height(&self) -> i32 {
        return self.height;
    }

    pub fn snake_queue(&self) -> &VecDeque<(i32, i32)> {
        return &self.snake_queue;
    }
}
