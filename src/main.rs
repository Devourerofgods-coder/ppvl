mod random_walk;
mod large_prime_gen;
use std::io;

fn main() {
    println!("Choose program:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let program:i32 = input.trim().parse().unwrap();
    match program {
        1 => random_walk::random_walk(),
        2 => large_prime_gen::print_prime(),
        _ => println!("Error program")
    }
}
