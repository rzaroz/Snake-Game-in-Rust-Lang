use ::rand;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake Game".to_string(),
        window_width: 800,
        window_height: 500,
        window_resizable: false,
        ..Default::default()
    }
}

// Spawn apple
fn random_apple(squares: &mut Vec<Vec<SquareData>>, max_width: usize, max_height: usize) -> SquareData{
    let x = rand::random_range(0..max_width);
    let y = rand::random_range(0..max_height);
    squares[y][x]
}

// Update snake body
fn update_snake(snake: &mut Vec<SnakePos>) {
    for idx in (0..snake.len()).rev() {
        if idx != 0 {
            snake[idx].idx = snake[idx - 1].idx;
            snake[idx].idy = snake[idx - 1].idy;
        }
    }
}

// Check if snake touch his own body
fn check_lost(snake: &Vec<SnakePos>) -> bool {
    let snake_head = snake[0];
    for body in 1..snake.len() {
        if (snake[body].idy == snake_head.idy) & (snake[body].idx == snake_head.idx) {
            return true;
        }
    }
    false
}

fn draw_snake_head(x: f32, y: f32, w: f32, h: f32) {
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let r = w.min(h) * 0.46;

    // Head
    draw_circle(cx, cy, r, GREEN);
    draw_circle_lines(cx, cy, r, 2.0, DARKGREEN);

    // Eyes
    let eye_y = y + h * 0.35;

    draw_circle(x + w * 0.30, eye_y, w * 0.14, WHITE);
    draw_circle(x + w * 0.70, eye_y, w * 0.14, WHITE);

    // Pupils
    draw_circle(x + w * 0.33, eye_y, w * 0.07, BLACK);
    draw_circle(x + w * 0.73, eye_y, w * 0.07, BLACK);

    // Mouth
    draw_line(
        x + w * 0.32, y + h * 0.68,
        x + w * 0.50, y + h * 0.75,
        2.0, DARKGREEN
    );

    draw_line(
        x + w * 0.50, y + h * 0.75,
        x + w * 0.68, y + h * 0.68,
        2.0, DARKGREEN
    );

    // Tongue
    draw_line(
        cx, y + h * 0.75,
        cx, y + h * 0.90,
        2.0, RED
    );

    draw_line(
        cx, y + h * 0.90,
        cx - w * 0.07, y + h * 0.96,
        1.5, RED
    );

    draw_line(
        cx, y + h * 0.90,
        cx + w * 0.07, y + h * 0.96,
        1.5, RED
    );
}

fn draw_snake_body(x: f32, y: f32, w: f32, h: f32) {
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let r = w.min(h) * 0.44;

    // Body
    draw_circle(cx, cy, r, GREEN);
    draw_circle_lines(cx, cy, r, 2.0, DARKGREEN);

    // Spots
    let spot_r = r * 0.12;

    draw_circle(
        cx - r * 0.35,
        cy - r * 0.15,
        spot_r,
        LIME
    );

    draw_circle(
        cx + r * 0.30,
        cy - r * 0.20,
        spot_r,
        LIME
    );

    draw_circle(
        cx,
        cy + r * 0.35,
        spot_r,
        LIME
    );
}

fn draw_snake(snake: &Vec<SnakePos>, squares: &Vec<Vec<SquareData>>) {
    let snake_head = &snake[0];
    let snake_head_square = &squares[snake_head.idy][snake_head.idx];

    draw_snake_head(
        snake_head_square.x,
        snake_head_square.y,
        snake_head_square.width,
        snake_head_square.height,
    );

    for idx in 1..snake.len() {
        let square = &squares[snake[idx].idy][snake[idx].idx];

        draw_snake_body(
            square.x,
            square.y,
            square.width,
            square.height
        );
    }
}

fn draw_apple(x: f32, y: f32, w: f32, h: f32) {
    // Apple Body
    draw_circle(
        x + w * 0.5,
        y + h * 0.55,
        w * 0.35,
        RED
    );

    // Stem
    draw_line(
        x + w * 0.5,
        y + h * 0.25,
        x + w * 0.5,
        y + h * 0.10,
        3.0,
        BROWN
    );

    // Leaf
    draw_ellipse(
        x + w * 0.62,
        y + h * 0.20,
        w * 0.12,
        h * 0.06,
        0.0,
        GREEN
    );
}

#[derive(Copy, Clone)]
struct SquareData {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[derive(Copy, Clone, Debug)]
struct SnakePos {
    idx: usize,
    idy: usize,
}

enum SnakeMove {
    Up,
    Down,
    Right,
    Left
}

#[macroquad::main(window_conf)]
async fn main() {
    let screen_width_var = screen_width();
    let screen_height_var = screen_height();
    let square_size: f32 = 50.0;
    let width_max: f32 = screen_width_var / square_size;
    let height_max: f32 = screen_height_var / square_size;

    let mut squares: Vec<Vec<SquareData>> = Vec::new();

    for idx in 0..height_max as i32 {
        let mut row: Vec<SquareData> = Vec::new();
        for jdx in 0..width_max as i32 {
            let new_square: SquareData = SquareData {
                x: jdx as f32 * square_size,
                y: idx as f32 * square_size,
                width: square_size,
                height: square_size,
            };
            row.push(new_square);
        }
        squares.push(row);
    }

    // Snake
    let middle_x = width_max as usize / 2;
    let middle_y = height_max as usize / 2 ;
    let mut snake: Vec<SnakePos> = Vec::from(
        [
            SnakePos {
                idx:middle_x,
                idy:middle_y,
            },
        ]
    );


    const CHANGE_TIME: f32 = 0.3;
    let mut timer = 0.0;
    let mut start_flag: bool = false;
    let mut snake_move: SnakeMove = SnakeMove::Right;
    let mut apple: SquareData = random_apple(&mut squares, width_max as usize, height_max as usize);
    let mut score: i32 = 0;
    let mut lost_status: bool = false;
    loop {
        clear_background(BLACK);

        if lost_status == false {
            timer += get_frame_time();

            if start_flag == false{
                draw_snake(&snake, &mut squares);
                start_flag = true;
            }

            if timer >= CHANGE_TIME {
                update_snake(&mut snake);
                match snake_move {
                    SnakeMove::Up => {
                        if snake[0].idy > 0 {
                            snake[0].idy -= 1;
                        } else {
                            snake[0].idy = height_max as usize - 1;
                        }
                    },

                    SnakeMove::Down => {
                        if snake[0].idy + 1 < height_max as usize {
                            snake[0].idy += 1;
                        } else {
                            snake[0].idy = 0;
                        }
                    },

                    SnakeMove::Right => {
                        if snake[0].idx + 1 < width_max as usize {
                            snake[0].idx += 1;
                        } else {
                            snake[0].idx = 0;
                        }
                    },

                    SnakeMove::Left => {
                        if snake[0].idx > 0 {
                            snake[0].idx -= 1;
                        } else {
                            snake[0].idx = width_max as usize - 1;
                        }
                    }
                }

                if (squares[snake[0].idy][snake[0].idx].y == apple.y) & (squares[snake[0].idy][snake[0].idx].x == apple.x) {
                    let snake_tail = snake[snake.len() - 1];
                    match snake_move {
                        SnakeMove::Up => {
                            snake.push(SnakePos {
                                idx: snake_tail.idx,
                                idy: (snake_tail.idy + 1) % height_max as usize
                            });
                        },

                        SnakeMove::Down => {
                            snake.push(SnakePos {
                                idx: snake_tail.idx,
                                idy: (snake_tail.idy + height_max as usize - 1)
                                    % height_max as usize
                            });
                        },

                        SnakeMove::Right => {
                            snake.push(SnakePos {
                                idx: (snake_tail.idx + width_max as usize - 1)
                                    % width_max as usize,
                                idy: snake_tail.idy
                            });
                        },

                        SnakeMove::Left => {
                            snake.push(SnakePos {
                                idx: (snake_tail.idx + 1) % width_max as usize,
                                idy: snake_tail.idy
                            });
                        }
                    }
                    apple = random_apple(&mut squares, width_max as usize, height_max as usize);
                    score += 1;
                }
                if check_lost(&snake) == true {
                    lost_status = true;
                }
                timer = 0.0;
            }

            draw_apple(apple.x, apple.y, apple.width, apple.height);
            draw_snake(&snake, &mut squares);

            if is_key_pressed(KeyCode::Right) {
                snake_move = SnakeMove::Right;
            }

            if is_key_pressed(KeyCode::Left) {
                snake_move = SnakeMove::Left;
            }

            if is_key_pressed(KeyCode::Up) {
                snake_move = SnakeMove::Up;
            }

            if is_key_pressed(KeyCode::Down) {
                snake_move = SnakeMove::Down;
            }
        } else {
            draw_text("Game Over!", 200.0, 250.0, 100.0, RED);
            draw_text("Press Space for Restart", 300.0, 300.0, 20.0, BLUE);
            if is_key_pressed(KeyCode::Space) {
                snake = Vec::from(
                    [
                        SnakePos {
                            idx:middle_x,
                            idy:middle_y,
                        },
                    ]
                );
                score = 0;
                lost_status = false;
                apple = random_apple(&mut squares, width_max as usize, height_max as usize);
                snake_move = SnakeMove::Right;
            }
        }


        draw_text(format!("SCORE: {}", score), 20.0, 40.0, 40.0, ORANGE);
        next_frame().await
    }
}