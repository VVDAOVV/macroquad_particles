#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use macroquad::prelude::*;

const NUM_NODES: usize = 50;
const NODE_SIZE: f32 = 3.0;
const CONNECTION_DISTANCE: f32 = 120.0;
const MOVE_SPEED: f32 = 0.8;

struct Node {
    pos: Vec2,
    vel: Vec2,
}

#[macroquad::main("Node Network")]
async fn main() {
    // macroquad RNG uses rand::gen_range
    let mut rng = rand::gen_range;

    // Create nodes across the entire screen
    let mut nodes: Vec<Node> = (0..NUM_NODES)
        .map(|_| Node {
            pos: vec2(
                rng(0.0, screen_width()),
                rng(0.0, screen_height()),
            ),
            vel: vec2(
                rng(-MOVE_SPEED, MOVE_SPEED),
                rng(-MOVE_SPEED, MOVE_SPEED),
            ),
        })
        .collect();

    loop {
        clear_background(BLACK);

        // Draw connections
        for i in 0..nodes.len() {
            for j in (i + 1)..nodes.len() {
                let p1 = nodes[i].pos;
                let p2 = nodes[j].pos;
                let distance = p1.distance(p2);

                if distance < CONNECTION_DISTANCE {
                    let opacity = 1.0 - (distance / CONNECTION_DISTANCE);
                    let gray = opacity;

                    draw_line(
                        p1.x,
                        p1.y,
                        p2.x,
                        p2.y,
                        1.0,
                        Color::new(gray, gray, gray, opacity),
                    );
                }
            }
        }

        // Move nodes + bounce
        for node in &mut nodes {
            node.pos += node.vel;

            // Bounce on edges
            if node.pos.x <= 0.0 || node.pos.x >= screen_width() {
                node.vel.x *= -1.0;
            }
            if node.pos.y <= 0.0 || node.pos.y >= screen_height() {
                node.vel.y *= -1.0;
            }

            // Draw node
            draw_circle(
                node.pos.x,
                node.pos.y,
                NODE_SIZE,
                Color::new(0.0, 1.0, 1.0, 1.0), // CYAN
            );
        }

        next_frame().await;
    }
}