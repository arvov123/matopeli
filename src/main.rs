use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::collections::VecDeque;

const GRID_W: i32 = 20;
const GRID_H: i32 = 20;
const CELL: f32 = 28.0;
const HUD_H: f32 = 64.0;

const BG: Color = Color::new(0.055, 0.060, 0.080, 1.0);
const BOARD: Color = Color::new(0.075, 0.082, 0.105, 1.0);
const GRID_LINE: Color = Color::new(0.115, 0.125, 0.160, 1.0);
const SNAKE_HEAD: Color = Color::new(0.45, 0.95, 0.55, 1.0);
const SNAKE_BODY: Color = Color::new(0.16, 0.62, 0.36, 1.0);
const FOOD: Color = Color::new(0.95, 0.33, 0.35, 1.0);
const TEXT: Color = Color::new(0.88, 0.90, 0.94, 1.0);
const DIM: Color = Color::new(0.55, 0.58, 0.66, 1.0);

const BASE_TICK: f32 = 0.15;
const MIN_TICK: f32 = 0.07;

fn window_conf() -> Conf {
    Conf {
        window_title: "Matopeli".to_owned(),
        window_width: (GRID_W as f32 * CELL) as i32,
        window_height: (HUD_H + GRID_H as f32 * CELL) as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    fn opposite(self, other: Dir) -> bool {
        matches!(
            (self, other),
            (Dir::Up, Dir::Down)
                | (Dir::Down, Dir::Up)
                | (Dir::Left, Dir::Right)
                | (Dir::Right, Dir::Left)
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Playing,
    Paused,
    GameOver,
}

struct Game {
    snake: VecDeque<(i32, i32)>,
    dir: Dir,
    pending: VecDeque<Dir>,
    food: (i32, i32),
    score: u32,
    best: u32,
    state: State,
    timer: f32,
    tick: f32,
}

impl Game {
    fn new() -> Self {
        let mut game = Game {
            snake: VecDeque::new(),
            dir: Dir::Right,
            pending: VecDeque::new(),
            food: (0, 0),
            score: 0,
            best: 0,
            state: State::Playing,
            timer: 0.0,
            tick: BASE_TICK,
        };
        game.reset();
        game
    }

    fn reset(&mut self) {
        self.snake.clear();
        let cx = GRID_W / 2;
        let cy = GRID_H / 2;
        self.snake.push_back((cx, cy));
        self.snake.push_back((cx - 1, cy));
        self.snake.push_back((cx - 2, cy));
        self.dir = Dir::Right;
        self.pending.clear();
        self.score = 0;
        self.timer = 0.0;
        self.tick = BASE_TICK;
        self.state = State::Playing;
        self.spawn_food();
    }

    fn spawn_food(&mut self) {
        let mut free: Vec<(i32, i32)> = Vec::new();
        for y in 0..GRID_H {
            for x in 0..GRID_W {
                let cell = (x, y);
                if !self.snake.iter().any(|&c| c == cell) {
                    free.push(cell);
                }
            }
        }
        if free.is_empty() {
            // Lauta täynnä: voitto, käsitellään pelin loppuna.
            self.state = State::GameOver;
            return;
        }
        let idx = gen_range(0, free.len());
        self.food = free[idx];
    }

    fn queue_dir(&mut self, dir: Dir) {
        let last = self.pending.back().copied().unwrap_or(self.dir);
        if dir != last && !last.opposite(dir) && self.pending.len() < 2 {
            self.pending.push_back(dir);
        }
    }

    fn handle_input(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            std::process::exit(0);
        }

        if is_key_pressed(KeyCode::P) {
            self.state = match self.state {
                State::Playing => State::Paused,
                State::Paused => State::Playing,
                State::GameOver => State::GameOver,
            };
        }

        if self.state == State::GameOver {
            if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
                let best = self.best;
                self.reset();
                self.best = best;
            }
            return;
        }

        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.queue_dir(Dir::Up);
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.queue_dir(Dir::Down);
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            self.queue_dir(Dir::Left);
        }
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            self.queue_dir(Dir::Right);
        }
    }

    fn update(&mut self, dt: f32) {
        if self.state != State::Playing {
            return;
        }
        self.timer += dt;
        while self.timer >= self.tick {
            self.timer -= self.tick;
            self.step();
            if self.state != State::Playing {
                break;
            }
        }
    }

    fn step(&mut self) {
        if let Some(dir) = self.pending.pop_front() {
            self.dir = dir;
        }

        let (dx, dy) = self.dir.delta();
        let (hx, hy) = *self.snake.front().expect("mato ei voi olla tyhjä");
        let head = (hx + dx, hy + dy);

        if head.0 < 0 || head.0 >= GRID_W || head.1 < 0 || head.1 >= GRID_H {
            self.die();
            return;
        }

        let eating = head == self.food;
        // Häntä liikkuu pois, joten sitä ei tarvitse väistää ellei syödä.
        let body_len = if eating {
            self.snake.len()
        } else {
            self.snake.len().saturating_sub(1)
        };
        if self.snake.iter().take(body_len).any(|&c| c == head) {
            self.die();
            return;
        }

        self.snake.push_front(head);
        if eating {
            self.score += 1;
            self.tick = (BASE_TICK - self.score as f32 * 0.004).max(MIN_TICK);
            self.spawn_food();
        } else {
            self.snake.pop_back();
        }
    }

    fn die(&mut self) {
        self.state = State::GameOver;
        if self.score > self.best {
            self.best = self.score;
        }
    }

    fn draw(&self) {
        clear_background(BG);

        let board_y = HUD_H;
        draw_rectangle(0.0, board_y, GRID_W as f32 * CELL, GRID_H as f32 * CELL, BOARD);

        // Ruudukko
        for x in 0..=GRID_W {
            let px = x as f32 * CELL;
            draw_line(px, board_y, px, board_y + GRID_H as f32 * CELL, 1.0, GRID_LINE);
        }
        for y in 0..=GRID_H {
            let py = board_y + y as f32 * CELL;
            draw_line(0.0, py, GRID_W as f32 * CELL, py, 1.0, GRID_LINE);
        }

        // Ruoka
        let (fx, fy) = self.food;
        let pulse = (get_time() as f32 * 5.0).sin() * 2.0;
        let cx = fx as f32 * CELL + CELL / 2.0;
        let cy = board_y + fy as f32 * CELL + CELL / 2.0;
        draw_circle(cx, cy, CELL * 0.32 + pulse, FOOD);
        draw_circle(cx - 3.0, cy - 4.0, 2.5, Color::new(1.0, 1.0, 1.0, 0.55));

        // Mato
        let len = self.snake.len().max(1) as f32;
        for (i, &(sx, sy)) in self.snake.iter().enumerate() {
            let t = i as f32 / len;
            let color = if i == 0 {
                SNAKE_HEAD
            } else {
                lerp_color(SNAKE_HEAD, SNAKE_BODY, 0.25 + t * 0.75)
            };
            let inset = if i == 0 { 1.0 } else { 2.0 };
            draw_rounded_rect(
                sx as f32 * CELL + inset,
                board_y + sy as f32 * CELL + inset,
                CELL - inset * 2.0,
                CELL - inset * 2.0,
                6.0,
                color,
            );
        }

        // Silmät
        if let Some(&(hx, hy)) = self.snake.front() {
            let base_x = hx as f32 * CELL + CELL / 2.0;
            let base_y = board_y + hy as f32 * CELL + CELL / 2.0;
            let (ox, oy) = self.dir.delta();
            let (ex, ey) = if ox != 0 { (4.0, 5.0) } else { (5.0, 4.0) };
            let fwd = 4.0;
            let eye1 = (base_x + ox as f32 * fwd - ey, base_y + oy as f32 * fwd - ex);
            let eye2 = (base_x + ox as f32 * fwd + ey, base_y + oy as f32 * fwd + ex);
            draw_circle(eye1.0, eye1.1, 2.6, Color::new(0.03, 0.08, 0.05, 1.0));
            draw_circle(eye2.0, eye2.1, 2.6, Color::new(0.03, 0.08, 0.05, 1.0));
        }

        self.draw_hud();

        match self.state {
            State::Paused => self.draw_overlay("TAUKO", "Jatka painamalla P", TEXT),
            State::GameOver => self.draw_overlay(
                "PELI OHI",
                "Välilyönti = uusi peli   ·   Esc = lopeta",
                FOOD,
            ),
            State::Playing => {}
        }
    }

    fn draw_hud(&self) {
        draw_rectangle(0.0, 0.0, screen_width(), HUD_H, BG);
        draw_text("MATOPELI", 20.0, 40.0, 30.0, TEXT);

        let score_text = format!("Pisteet: {}", self.score);
        let best_text = format!("Ennätys: {}", self.best);
        let best_dims = measure_text(&best_text, None, 24, 1.0);
        let score_dims = measure_text(&score_text, None, 24, 1.0);

        draw_text(
            &best_text,
            screen_width() - best_dims.width - 20.0,
            40.0,
            24.0,
            DIM,
        );
        draw_text(
            &score_text,
            screen_width() - best_dims.width - score_dims.width - 42.0,
            40.0,
            24.0,
            TEXT,
        );
    }

    fn draw_overlay(&self, title: &str, subtitle: &str, title_color: Color) {
        draw_rectangle(
            0.0,
            HUD_H,
            screen_width(),
            screen_height() - HUD_H,
            Color::new(0.0, 0.0, 0.0, 0.62),
        );

        let cx = screen_width() / 2.0;
        let cy = HUD_H + (screen_height() - HUD_H) / 2.0;

        let t_dims = measure_text(title, None, 56, 1.0);
        draw_text(title, cx - t_dims.width / 2.0, cy - 10.0, 56.0, title_color);

        let s_dims = measure_text(subtitle, None, 24, 1.0);
        draw_text(
            subtitle,
            cx - s_dims.width / 2.0,
            cy + 42.0,
            24.0,
            DIM,
        );
    }
}

fn draw_rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    let r = r.min(w / 2.0).min(h / 2.0);
    draw_rectangle(x + r, y, w - r * 2.0, h, color);
    draw_rectangle(x, y + r, r, h - r * 2.0, color);
    draw_rectangle(x + w - r, y + r, r, h - r * 2.0, color);
    draw_circle(x + r, y + r, r, color);
    draw_circle(x + w - r, y + r, r, color);
    draw_circle(x + r, y + h - r, r, color);
    draw_circle(x + w - r, y + h - r, r, color);
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();

    loop {
        game.handle_input();
        game.update(get_frame_time());
        game.draw();

        next_frame().await;
    }
}
