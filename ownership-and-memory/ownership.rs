fn print_name(name: &String) { //Immutable reference
    println!("{}", name);
}

fn change_name(name: &mut String) { //Mutable reference
    name.push_str(" Rathinavel");
}

fn checkout(cart: &mut Vec<String>) {
    cart.clear();
}

fn display_cart(cart: &Vec<String>) {
    println!("Cart: {:?}", cart);
}

fn main() {
    /*====OWNERSHIP====*/
    let a = String::from("Rust");
    let b = a; //Transfers ownership from a to b
    println!("{}", b);
    //println!("{}", a); //compile error
    let c = b.clone(); //can clone instead of transfer the ownership
    println!("{}", b);
    println!("{}", c);

    let age1 = 25;
    let age2 = age1; //i32 implement a Rust trait called Copy
    println!("{}", age1); //Instead of transfering ownership, Rust copies their value
    println!("{}", age2);

    /*====BORROWING====*/  //Allow multiple parts of a program to access the same data without transfering ownership
    let mut name = String::from("Karthik");
    print_name(&name); //& - creates a reference - A reference lets another part of your program access a value without taking ownership of it
    //print_name(name); //the ownership itself moves to the function variable 'name'
    println!("{}", name);
    //Two types of reference - Immutable reference(read-only reference), Mutable reference(allows modification)
    //We can also have multiple immutable references simultaneously
    let ref1 = &name;
    let ref2 = &name;
    let ref3 = &name;
    println!("{}", ref1); //Multiple readers are fine
    println!("{}", ref2);
    println!("{}", ref3);
    change_name(&mut name); //You can have exactly one mutable reference
    println!("{}", name);
    //let mut name = String::from("Arun");
    //let ref1 = &mut name;
    //let ref2 = &mut name;
    //println!("{} {}", ref1, ref2); //CTE
    //++You can't have an active immutable and mutable reference to the same value at the same time.
    //++because the immutable reference expects the value not to change, but the mutable reference can change it.

    //Shopping cart Example (E-commerce app)
    let mut cart = vec![
        String::from("Laptop"),
        String::from("Mouse")
    ];
    let cart_ref = &cart;
    checkout(&mut cart); //CTE = Immutable reference is still being used while a mutable borrow is attempted
    display_cart(cart_ref);
    
    //IT STILL WORK AS PYTHON AND JAVA - It prevents conflicting access patterns that can lead to memory-safety problems and data races.
    //checkout(&mut cart);
    //display_cart(&cart);
}

/*
Type   - Assignment behavior
i32    - Copy
f64    - Copy
bool   - Copy
char   - Copy
String - Move
*/
//String doesn't implement Copy because copying it implicitly could involve allocating and copying heap memory
