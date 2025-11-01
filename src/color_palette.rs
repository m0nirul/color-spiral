pub fn interpolate_color(color1: (u8, u8, u8), color2: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let r = color1.0 as f32 + (color2.0 - color1.0) as f32 * t;
    let g = color1.1 as f32 + (color2.1 - color1.1) as f32 * t;
    let b = color1.2 as f32 + (color2.2 - color1.2) as f32 * t;
    (
        r.round().clamp(0.0, 255.0) as u8,
        g.round().clamp(0.0, 255.0) as u8,
        b.round().clamp(0.0, 255.0) as u8
    )
}

// Existing functions remain unchanged