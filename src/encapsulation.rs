use crate::inheritance::Fruit;

pub struct Apple {
    variety: String,
    ripeness: f32,
    weight_grams: u32,
}

impl Apple {
    pub fn new(variety: String, weight_grams: u32) -> Self {
        Self {
            variety,
            ripeness: 0.0,
            weight_grams,
        }
    }

    pub fn ripen(&mut self, days: u32) {
        self.ripeness = (self.ripeness + days as f32 * 0.1).min(1.0);
    }

    pub fn is_ripe(&self) -> bool {
        self.ripeness >= 0.8
    }

    pub fn get_variety(&self) -> &str {
        &self.variety
    }

    pub fn get_weight(&self) -> u32 {
        self.weight_grams
    }

    pub fn eat(self) -> String {
        if self.is_ripe() {
            format!("Delicious {} apple! Very tasty.", self.variety)
        } else {
            format!("This {} apple isn't quite ready yet.", self.variety)
        }
    }
}

pub struct Orange {
    segments: u8,
    juice_level: f32,
    is_peeled: bool,
}

impl Orange {
    pub fn new(segments: u8) -> Self {
        Self {
            segments,
            juice_level: 1.0,
            is_peeled: false,
        }
    }

    pub fn peel(&mut self) -> Result<(), &'static str> {
        if self.is_peeled {
            Err("Orange is already peeled!")
        } else {
            self.is_peeled = true;
            Ok(())
        }
    }

    pub fn squeeze(&mut self) -> f32 {
        let juice_extracted = self.juice_level * 0.3;
        self.juice_level -= juice_extracted;
        juice_extracted
    }

    pub fn get_segments(&self) -> u8 {
        self.segments
    }

    pub fn is_peeled(&self) -> bool {
        self.is_peeled
    }
}

impl Fruit for Apple {
    fn get_name(&self) -> &str { "apple" }
    fn get_color(&self) -> &str { 
        match self.variety.as_str() {
            "Granny Smith" => "green",
            "Red Delicious" => "red",
            _ => "red"
        }
    }
    fn is_sweet(&self) -> bool { self.ripeness > 0.6 }
}

impl Fruit for Orange {
    fn get_name(&self) -> &str { "orange" }
    fn get_color(&self) -> &str { "orange" }
    fn is_sweet(&self) -> bool { true }
}