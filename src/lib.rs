use macroquad::prelude::*;

#[macroquad::main("Void Launcher")]
async fn main() {
    let mut status = "Minecraft 26.3 - Android 8".to_string();

    loop {
        clear_background(Color::from_rgba(18, 18, 18, 255));

        let w = screen_width();
        let h = screen_height();

        draw_text("VOID LAUNCHER", w / 2.0 - 150.0, h * 0.30, 42.0, WHITE);
        draw_text(&status, w / 2.0 - 140.0, h * 0.40, 24.0, GRAY);

        // زر PLAY
        let btn = Rect::new(w / 2.0 - 110.0, h * 0.55, 220.0, 65.0);
        let mouse = mouse_position();
        let hover = btn.contains(vec2(mouse.0, mouse.1));

        draw_rectangle(
            btn.x, btn.y, btn.w, btn.h,
            if hover { GREEN } else { DARKGREEN },
        );
        draw_text("PLAY", btn.x + 75.0, btn.y + 42.0, 32.0, WHITE);

        if hover && is_mouse_button_pressed(MouseButton::Left) {
            status = "Loading 26.3...".to_string();
        }

        next_frame().await;
    }
}
