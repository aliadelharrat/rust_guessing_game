use std::io;

use rand::{Rng, rng};

fn main() {
    let random_number = random_in_range(1, 100);
    loop {
        let choice = read_user_number("> Choose number between 1 & 100:");
        match choice {
            n if n > random_number => println!("Your guess was too HIGH!"),
            n if n < random_number => println!("Your guess was too LOW!"),
            _ => {
                println!("Congrats, You've chosen the right answer.");
                break;
            }
        }
    }
}

fn random_in_range(x: i32, y: i32) -> i32 {
    let random = rng().random_range(x..y + 1);
    random
}

fn read_user_number(msg: &str) -> i32 {
    let mut buffer = String::new();
    println!("{msg}");
    let _ = io::stdin().read_line(&mut buffer);
    let number: i32 = buffer.trim().parse().unwrap();
    number
}
