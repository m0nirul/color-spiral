pub struct ColorPalette {
    pub colors: Vec<String>,
}

impl ColorPalette {
    pub fn new() -> Self {
        Self {
            colors: vec!["#FF5733".to_string(), "#33FF57".to_string(), "#3357FF".to_string(), "#F333FF".to_string()],
        }
    }

    pub fn get_random_color(&self) -> &str {
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();
        self.colors.choose(&mut rng).unwrap()
    }
}
