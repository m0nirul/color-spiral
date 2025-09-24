pub mod renderer {
    use crate::color_palette::ColorPalette;
    use image::{RgbImage, Rgb};

    pub struct SpiralConfig {
        pub depth: u32,
        pub turns: f32,
        pub color_palette: ColorPalette,
    }

    pub fn render_spiral(config: &SpiralConfig, size: u32) -> RgbImage {
        let mut img = RgbImage::new(size, size);
        let center = (size as f32 / 2.0, size as f32 / 2.0);
        for i in 0..config.depth {
            let angle = i as f32 / config.depth as f32 * config.turns * 2.0 * std::f32::consts::PI;
            let radius = (i as f32 / config.depth as f32) * (size as f32 / 2.0);
            let x = center.0 + radius * angle.cos();
            let y = center.1 + radius * angle.sin();
            if x >= 0.0 && y >= 0.0 && x < size as f32 && y < size as f32 {
                let color = config.color_palette.get_color(i as usize);
                img.put_pixel(x as u32, y as u32, Rgb(color));
            }
        }
        img
    }
}
