use macroquad::prelude::*;

pub fn button(x: f32, y: f32, w: f32, h: f32, f: u16, label: Option<&str>, texture: Option<&Texture2D>, font: Option<&Font>, color: Color) -> bool {
    let (mx, my) = mouse_position();
    let hovered = mx >= x && mx <= x + w && my >= y && my <= y + h;
    let box_color = if hovered { DARKGRAY } else { GRAY };
    draw_rectangle(x, y, w, h, box_color);
    if let Some(tex) = texture {
        draw_texture_ex(tex, x, y, WHITE, DrawTextureParams{dest_size: Some(vec2(w, h)), ..Default::default()},);
    }
    if let Some(text) = label {
        let dim = measure_text(text, None, f, 1.0);
        draw_text_ex(text, x + w / 2.0 - dim.width /2.0, y + h / 2.0 + dim.height / 2.0, TextParams{font: font, font_size: f as u16, color: color, ..Default::default()},);
    }
    let mouse = is_mouse_button_pressed(MouseButton::Left);
    if mouse {
        println!("mouse pressed");   
    }
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

