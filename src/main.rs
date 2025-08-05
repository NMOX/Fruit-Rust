use fruit_rust_oop::{
    encapsulation::*,
    inheritance::*,
    polymorphism::*,
    abstraction::*,
};

fn main() {
    println!("🍎 Fruit-Rust: OOP Concepts in Rust 🍊\n");
    
    demonstrate_encapsulation();
    demonstrate_inheritance();
    demonstrate_polymorphism();
    demonstrate_abstraction();
}

fn demonstrate_encapsulation() {
    println!("=== ENCAPSULATION ===");
    println!("Private fields with public methods for controlled access\n");

    let mut apple = Apple::new("Granny Smith".to_string(), 150);
    println!("Created apple: {} ({}g)", apple.get_variety(), apple.get_weight());
    println!("Is ripe? {}", apple.is_ripe());
    
    apple.ripen(10);
    println!("After ripening 10 days...");
    println!("Is ripe? {}", apple.is_ripe());
    println!("{}\n", apple.eat());

    let mut orange = Orange::new(8);
    println!("Created orange with {} segments", orange.get_segments());
    match orange.peel() {
        Ok(()) => println!("Orange peeled successfully!"),
        Err(e) => println!("Error: {}", e),
    }
    let juice = orange.squeeze();
    println!("Squeezed {:.2} units of juice\n", juice);
}

fn demonstrate_inheritance() {
    println!("=== INHERITANCE (via Traits) ===");
    println!("Traits provide shared behavior and interface contracts\n");

    let mut banana = Banana::new(18.0);
    let lemon = Lemon::new(6.0);
    let lime = Lime::new("small".to_string());

    println!("Banana: {}", banana.describe());
    banana.age_days(5);
    println!("After aging: {}", banana.describe());
    println!();

    println!("Lemon: {}", lemon.describe());
    println!("Acidity: {:.1}", lemon.get_acidity());
    println!("Has Vitamin C: {}", lemon.has_vitamin_c());
    println!();

    println!("Lime: {}", lime.describe());
    println!("Acidity: {:.1}", lime.get_acidity());
    println!();
}

fn demonstrate_polymorphism() {
    println!("=== POLYMORPHISM ===");
    println!("Generic functions and trait objects for flexible code\n");

    let banana = Banana::new(20.0);
    let lemon = Lemon::new(5.5);
    
    println!("Generic function calls:");
    println!("{}", describe_fruit(&banana));
    println!("{}", describe_citrus(&lemon));
    println!();

    let mut basket = FruitBasket::new();
    basket.add_fruit(Box::new(banana));
    basket.add_fruit(Box::new(lemon));
    basket.add_fruit(Box::new(Lime::new("medium".to_string())));

    println!("Fruit basket contents:");
    for (i, description) in basket.describe_all().iter().enumerate() {
        println!("{}. {}", i + 1, description);
    }
    println!("Sweet fruits in basket: {}\n", basket.count_sweet_fruits());

    let grape = Grape::new("Red".to_string(), 0.18);
    println!("Grape: {}", grape.describe());
    println!("Juice extracted: {:.1}ml of {} juice\n", 
             grape.extract_juice(), grape.juice_color());
}

fn demonstrate_abstraction() {
    println!("=== ABSTRACTION ===");
    println!("Traits hide implementation details behind interfaces\n");

    let mut apple_crate: Crate<Apple> = Crate::new(5);
    let mut grape_bag: Bag<Grape> = Bag::new(800.0);

    let apples = vec![
        Apple::new("Red Delicious".to_string(), 180),
        Apple::new("Fuji".to_string(), 160),
        Apple::new("Gala".to_string(), 140),
    ];

    let grapes = vec![
        Grape::new("Red".to_string(), 0.16),
        Grape::new("Green".to_string(), 0.14),
        Grape::new("Purple".to_string(), 0.20),
    ];

    println!("Apple crate capacity: {}", apple_crate.capacity());
    let (added, failed) = manage_storage(&mut apple_crate, apples);
    println!("Added {} apples, failed to add {}", added, failed);
    println!("Space remaining in crate: {}\n", apple_crate.space_remaining());

    println!("Grape bag capacity: {}", grape_bag.capacity());
    let (added, failed) = manage_storage(&mut grape_bag, grapes);
    println!("Added {} grapes, failed to add {}", added, failed);
    
    println!("\n=== Demo Complete! ===");
    println!("This project shows how Rust achieves OOP goals through:");
    println!("• Structs + impl blocks (encapsulation)");
    println!("• Traits + composition (inheritance)");  
    println!("• Generics + trait objects (polymorphism)");
    println!("• Interface traits (abstraction)");
}