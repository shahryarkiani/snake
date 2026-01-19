use rand::Rng;
use std::collections::VecDeque;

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
    fruit_pos: (i32, i32),
}

impl SnakeGame {
    pub fn new(width: i32, height: i32) -> Self {
        let mut initial_positions: VecDeque<(i32, i32)> = VecDeque::default();
        initial_positions.push_back((0, 0));
        initial_positions.push_back((1, 0));

        Self {
            width,
            height,
            snake_dir: Direction::RIGHT,
            snake_queue: initial_positions,
            fruit_pos: (10, 10),
        }
    }

    // snake position is an ordered list of where the snake is
    // [0, 0] [0, 1]: headIdx = 1, len = 2
    // [0, 0] [0, 1], [0, 2]: headIdx = 2, len = 3

    // The tail of the snake is at (headIdx + 1) % len

    pub fn update(&mut self, mut dir: Direction) {
        let (cur_x, cur_y) = unsafe { self.snake_queue.back().unwrap_unchecked().clone() };

        // Can't move in the exact opposite direction of where the snake is going
        if self.is_opposite_direction(dir) {
            dir = self.snake_dir;
        } else {
            self.snake_dir = dir;
        }

        let next_pos = match dir {
            Direction::UP => (cur_x, cur_y + 1),
            Direction::DOWN => (cur_x, cur_y - 1),
            Direction::RIGHT => (cur_x + 1, cur_y),
            Direction::LEFT => (cur_x - 1, cur_y),
        };

        if !self.is_in_bounds(next_pos) {
            return;
        }

        if next_pos != self.fruit_pos {
            self.snake_queue.pop_front();

            while self.is_in_snake(next_pos) {
                // the snake bites off its own tail
                self.snake_queue.pop_front();
            }
        } else {
            self.update_fruit();
        }
        self.snake_queue.push_back(next_pos);
    }

    fn is_in_bounds(&self, pos: (i32, i32)) -> bool {
        let (x, y) = pos;
        return x >= 0 && x < self.width && y >= 0 && y < self.height;
    }

    fn is_opposite_direction(&self, dir: Direction) -> bool {
        return self.snake_dir == Direction::UP && dir == Direction::DOWN
            || self.snake_dir == Direction::RIGHT && dir == Direction::LEFT
            || self.snake_dir == Direction::DOWN && dir == Direction::UP
            || self.snake_dir == Direction::LEFT && dir == Direction::RIGHT;
    }

    fn is_in_snake(&self, pos: (i32, i32)) -> bool {
        return self.snake_queue.contains(&pos);
    }

    fn update_fruit(&mut self) {
        // Simple algorithm, randomly generate an x and y value
        // and see if it doesn't conflict with an existing location
        let mut rng = rand::rng();

        loop {
            let fruit_x = rng.random_range(0..self.width);
            let fruit_y = rng.random_range(0..self.height);
            let fruit_pos = (fruit_x, fruit_y);
            if !self.is_in_snake(fruit_pos) {
                self.fruit_pos = fruit_pos;
                break;
            }
        }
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

    pub fn fruit_pos(&self) -> (i32, i32) {
        return self.fruit_pos;
    }
}
