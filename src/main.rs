use macroquad::{input::*, prelude::*};

#[macroquad::main("Chaikin")]
async fn main() {
    let mut original_points: Vec<(f32, f32)> = Vec::new();
    let mut current_points: Vec<(f32, f32)> = Vec::new();
    let mut animation_step = 0;
    let mut timer = 0;
    let mut start_animation = false;

    while !is_key_down(KeyCode::Escape) {
        clear_background(BLACK);
        // hna add evnt on mousebtton
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            original_points.push((mx, my));
            animation_step = 0;
            start_animation = false;
        }

        // hna add evnt on enter
        if is_key_pressed(KeyCode::Enter) && original_points.len() > 1 {
            current_points = original_points.clone();
            animation_step = 0;
            timer = 0;
            start_animation = true;
        }

        if start_animation {
            timer += 1;
            if timer >= 30 {
                if animation_step < 7 {
                    ckiakin(&mut current_points);
                    animation_step += 1;
                } else {
                    current_points = original_points.clone();
                    animation_step = 0;
                }
                timer = 0;
            }
        }
// hna bouns  clear the screen
        if is_key_pressed(KeyCode::Space) {
            current_points.clear();
            original_points.clear();
            animation_step = 0;
            start_animation = false;

        }

        for (x, y) in &original_points {
            draw_circle(*x, *y, 5.0, RED);
        }

        if current_points.len() > 1 {
            for i in 0..current_points.len() - 1 {
                let (x1, y1) = current_points[i];
                let (x2, y2) = current_points[i + 1];
                draw_line(x1, y1, x2, y2, 2.0, WHITE);
            }
        }

        next_frame().await;
    }
}

fn ckiakin(points: &mut Vec<(f32, f32)>) {
    if points.len() < 2 {
        return;
    }

    let mut new_points = Vec::new();
    new_points.push(points[0]);

    for i in 0..points.len() - 1 {
        let (x1, y1) = points[i];
        let (x2, y2) = points[i + 1];

        let qx = 0.75 * x1 + 0.25 * x2;
        let qy = 0.75 * y1 + 0.25 * y2;

        let rx = 0.25 * x1 + 0.75 * x2;
        let ry = 0.25 * y1 + 0.75 * y2;

        new_points.push((qx, qy));
        new_points.push((rx, ry));
    }

    new_points.push(points[points.len() - 1]);
    *points = new_points;
}
