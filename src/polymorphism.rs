use crate::inheritance::{Fruit, Citrus};
use std::fmt::Display;

pub fn describe_fruit<T: Fruit>(fruit: &T) -> String {
    format!("Generic description: {}", fruit.describe())
}

pub fn describe_citrus<T: Citrus>(citrus: &T) -> String {
    format!("{} - Acidity: {:.1}", citrus.describe(), citrus.get_acidity())
}

pub struct FruitBasket {
    fruits: Vec<Box<dyn Fruit>>,
}

impl FruitBasket {
    pub fn new() -> Self {
        Self { fruits: Vec::new() }
    }

    pub fn add_fruit(&mut self, fruit: Box<dyn Fruit>) {
        self.fruits.push(fruit);
    }

    pub fn describe_all(&self) -> Vec<String> {
        self.fruits.iter().map(|fruit| fruit.describe()).collect()
    }

    pub fn count_sweet_fruits(&self) -> usize {
        self.fruits.iter().filter(|fruit| fruit.is_sweet()).count()
    }
}

pub trait Juiceable {
    fn extract_juice(&self) -> f32;
    fn juice_color(&self) -> &str;
}

pub struct Grape {
    pub variety: String,
    pub sugar_content: f32,
}

impl Grape {
    pub fn new(variety: String, sugar_content: f32) -> Self {
        Self { variety, sugar_content }
    }
}

impl Fruit for Grape {
    fn get_name(&self) -> &str { "grape" }
    fn get_color(&self) -> &str { 
        match self.variety.as_str() {
            "Red" => "red",
            "Green" => "green",
            _ => "purple"
        }
    }
    fn is_sweet(&self) -> bool { self.sugar_content > 0.15 }
}

impl Juiceable for Grape {
    fn extract_juice(&self) -> f32 {
        self.sugar_content * 10.0
    }
    
    fn juice_color(&self) -> &str {
        match self.variety.as_str() {
            "Green" => "light green",
            _ => "dark purple"
        }
    }
}

impl<T: Juiceable> Juiceable for &T {
    fn extract_juice(&self) -> f32 {
        (*self).extract_juice()
    }
    
    fn juice_color(&self) -> &str {
        (*self).juice_color()
    }
}

pub fn make_juice<T: Juiceable + Display>(fruit: T) -> String {
    format!("Made {:.1}ml of {} juice from {}", 
            fruit.extract_juice(), 
            fruit.juice_color(),
            fruit)
}

impl Display for Grape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} grape", self.variety)
    }
}