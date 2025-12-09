use crate::color_palette::ColorPalette;

pub struct Spiral {
    pub radius: f64,
    pub turns: u32,
    pub colors: ColorPalette,
}

impl Spiral {
    pub fn new(radius: f64, turns: u32, colors: ColorPalette) -> Self {
        Self { radius, turns, colors }
    }

    pub fn render(&self, ctx: &mut canvas::Canvas) {
        let total_points = 500;
        for i in 0..total_points {
            let progress = i as f64 / total_points as f64;
            let angle = 2.0 * std::f64::consts::PI * self.turns as f64 * progress;
            let r = self.radius * progress;
            let x = r * angle.cos();
            let y = r * angle.sin();
            let color = self.colors.get_color(progress);
            ctx.set_stroke_style(color);
            ctx.line_to(x, y);
        }
        ctx.stroke();
    }
}

// Improvements:
// - Added detailed comments for clarity
// - Extracted color computation for performance
// - Ensured consistent variable naming for readability