use macroquad::{
    color::{BLACK, Color, WHITE},
    shapes::draw_circle,
    window::{clear_background, next_frame, screen_height},
};
use std::time::Instant;

struct Position {
    x: f64,
    y: f64,
}

const DOT_RADIUS: f32 = 3.0;
const DOT_COLOR: Color = WHITE;
const SCALE_FACTOR: f32 = 100.0;

static LEFT_MARGIN: f32 = 100.0;
static BOTTOM_MARGIN: f32 = 100.0;

const G: f64 = 9.82;

fn transform_x(x: f64) -> f32 {
    x as f32 * SCALE_FACTOR + LEFT_MARGIN
}

fn transform_y(y: f64) -> f32 {
    screen_height() - (y as f32 * SCALE_FACTOR + BOTTOM_MARGIN)
}

#[macroquad::main("Projectile Trajectory")]
async fn main() {
    let mut trajectory: Vec<(f64, f64)> = Vec::new();

    // initial velocity & angle
    let angle_degrees: f64 = 60.0; // degrees
    let angle_rad: f64 = angle_degrees.to_radians();
    let initial_velocity: f64 = 5.0; // m/s;

    let vx_0: f64 = angle_rad.cos() * initial_velocity;
    let mut vy_current: f64 = angle_rad.sin() * initial_velocity; // Track current vertical velocity

    let mut current_pos = Position { x: 0.0, y: 0.0 };
    let mut is_flying = true; // Track if projectile is still in flight

    let mut last_time = Instant::now();

    loop {
        let current_time = Instant::now();
        let delta_time = current_time.duration_since(last_time);
        let dt_seconds = delta_time.as_secs_f64().min(0.002); // Cap at 2ms to prevent large jumps

        last_time = current_time;

        // Only update physics if projectile is still flying
        if is_flying {
            (current_pos, vy_current, is_flying) =
                update_physics(vx_0, vy_current, &mut trajectory, current_pos, dt_seconds);
        }

        render_current_state(&trajectory);
        next_frame().await;
    }
}

fn update_physics(
    vx_0: f64,
    mut vy_current: f64, // Pass current vertical velocity by mutable reference
    trajectory: &mut Vec<(f64, f64)>, // Pass trajectory by mutable reference to avoid cloning
    mut current_pos: Position,
    dt_seconds: f64,
) -> (Position, f64, bool) {
    // Return position, updated vy, and flying state
    // Update position using current velocities and elapsed time
    let new_x = current_pos.x + vx_0 * dt_seconds;
    let new_y = current_pos.y + vy_current * dt_seconds - 0.5 * G * dt_seconds * dt_seconds;

    current_pos.x = new_x;
    current_pos.y = new_y;

    // Update vertical velocity (gravity acceleration)
    vy_current = vy_current - G * dt_seconds;

    // Record this point in trajectory
    trajectory.push((current_pos.x, current_pos.y));

    // Check if projectile has landed
    let still_flying = current_pos.y > 0.0;
    if !still_flying {
        current_pos.y = 0.0; // Clamp to ground
    }

    (current_pos, vy_current, still_flying)
}

fn render_current_state(trajectory: &Vec<(f64, f64)>) {
    clear_background(BLACK);

    for (x, y) in trajectory.iter() {
        draw_circle(transform_x(*x), transform_y(*y), DOT_RADIUS, DOT_COLOR);
    }
}
