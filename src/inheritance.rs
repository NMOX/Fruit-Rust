pub trait Fruit {
    fn get_name(&self) -> &str;
    fn get_color(&self) -> &str;
    fn is_sweet(&self) -> bool;
    fn describe(&self) -> String {
        format!("This is a {} {} that is {}sweet", 
                self.get_color(), 
                self.get_name(),
                if self.is_sweet() { "" } else { "not " })
    }
}

pub trait Citrus: Fruit {
    fn get_acidity(&self) -> f32;
    fn has_vitamin_c(&self) -> bool { true }
}

pub struct Banana {
    pub ripeness: f32,
    pub length_cm: f32,
}

impl Banana {
    pub fn new(length_cm: f32) -> Self {
        Self {
            ripeness: 0.2,
            length_cm,
        }
    }

    pub fn age_days(&mut self, days: u32) {
        self.ripeness = (self.ripeness + days as f32 * 0.1).min(1.0);
    }
}

impl Fruit for Banana {
    fn get_name(&self) -> &str { "banana" }
    
    fn get_color(&self) -> &str {
        match self.ripeness {
            r if r < 0.3 => "green",
            r if r < 0.7 => "yellow",
            _ => "brown"
        }
    }
    
    fn is_sweet(&self) -> bool {
        self.ripeness > 0.5
    }
}

pub struct Lemon {
    pub diameter_cm: f32,
    pub acidity: f32,
}

impl Lemon {
    pub fn new(diameter_cm: f32) -> Self {
        Self {
            diameter_cm,
            acidity: 0.6,
        }
    }
}

impl Fruit for Lemon {
    fn get_name(&self) -> &str { "lemon" }
    fn get_color(&self) -> &str { "yellow" }
    fn is_sweet(&self) -> bool { false }
}

impl Citrus for Lemon {
    fn get_acidity(&self) -> f32 {
        self.acidity
    }
}

pub struct Lime {
    pub size: String,
    pub acidity: f32,
}

impl Lime {
    pub fn new(size: String) -> Self {
        Self {
            size,
            acidity: 0.7,
        }
    }
}

impl Fruit for Lime {
    fn get_name(&self) -> &str { "lime" }
    fn get_color(&self) -> &str { "green" }
    fn is_sweet(&self) -> bool { false }
}

impl Citrus for Lime {
    fn get_acidity(&self) -> f32 {
        self.acidity
    }
}