use crate::inheritance::Fruit;

pub trait Storage {
    fn capacity(&self) -> usize;
    fn current_count(&self) -> usize;
    fn is_full(&self) -> bool {
        self.current_count() >= self.capacity()
    }
    fn space_remaining(&self) -> usize {
        self.capacity() - self.current_count()
    }
}

pub trait FruitStorage: Storage {
    type FruitType: Fruit;
    
    fn add_fruit(&mut self, fruit: Self::FruitType) -> Result<(), &'static str>;
    fn remove_fruit(&mut self) -> Option<Self::FruitType>;
    fn peek_fruit(&self) -> Option<&Self::FruitType>;
}

pub struct Crate<T: Fruit> {
    fruits: Vec<T>,
    max_capacity: usize,
}

impl<T: Fruit> Crate<T> {
    pub fn new(max_capacity: usize) -> Self {
        Self {
            fruits: Vec::new(),
            max_capacity,
        }
    }
}

impl<T: Fruit> Storage for Crate<T> {
    fn capacity(&self) -> usize {
        self.max_capacity
    }
    
    fn current_count(&self) -> usize {
        self.fruits.len()
    }
}

impl<T: Fruit> FruitStorage for Crate<T> {
    type FruitType = T;
    
    fn add_fruit(&mut self, fruit: T) -> Result<(), &'static str> {
        if self.is_full() {
            Err("Crate is full!")
        } else {
            self.fruits.push(fruit);
            Ok(())
        }
    }
    
    fn remove_fruit(&mut self) -> Option<T> {
        self.fruits.pop()
    }
    
    fn peek_fruit(&self) -> Option<&T> {
        self.fruits.last()
    }
}

pub struct Bag<T: Fruit> {
    fruits: Vec<T>,
    weight_limit: f32,
    current_weight: f32,
}

impl<T: Fruit> Bag<T> {
    pub fn new(weight_limit: f32) -> Self {
        Self {
            fruits: Vec::new(),
            weight_limit,
            current_weight: 0.0,
        }
    }
    
    fn estimate_fruit_weight(_fruit: &T) -> f32 {
        100.0
    }
}

impl<T: Fruit> Storage for Bag<T> {
    fn capacity(&self) -> usize {
        (self.weight_limit / 100.0) as usize
    }
    
    fn current_count(&self) -> usize {
        self.fruits.len()
    }
}

impl<T: Fruit> FruitStorage for Bag<T> {
    type FruitType = T;
    
    fn add_fruit(&mut self, fruit: T) -> Result<(), &'static str> {
        let fruit_weight = Self::estimate_fruit_weight(&fruit);
        
        if self.current_weight + fruit_weight > self.weight_limit {
            Err("Bag weight limit exceeded!")
        } else {
            self.current_weight += fruit_weight;
            self.fruits.push(fruit);
            Ok(())
        }
    }
    
    fn remove_fruit(&mut self) -> Option<T> {
        if let Some(fruit) = self.fruits.pop() {
            self.current_weight -= Self::estimate_fruit_weight(&fruit);
            Some(fruit)
        } else {
            None
        }
    }
    
    fn peek_fruit(&self) -> Option<&T> {
        self.fruits.last()
    }
}

pub fn manage_storage<S: FruitStorage>(storage: &mut S, fruits: Vec<S::FruitType>) -> (usize, usize) {
    let mut added = 0;
    let mut failed = 0;
    
    for fruit in fruits {
        match storage.add_fruit(fruit) {
            Ok(()) => added += 1,
            Err(_) => failed += 1,
        }
    }
    
    (added, failed)
}