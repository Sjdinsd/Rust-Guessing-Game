
use std::io;
use rand::*;

fn main() {
    // define what WILL be used
    let mut input_num: Option<i32> = None;
    let mut terminal_input = String::new();

    // entry message
    println!("Please Guess a number 1-10");
    
    // loop while the input num is invalid
    // break when input_num != None
    while input_num == None {
        io::stdin().read_line(&mut terminal_input).unwrap();

        match terminal_input.trim().parse::<i32>() {
            Ok(n) => input_num = Some(n),
            Err(e) => println!("Please insert a number instead: {:?}", e),
        }
    }

    // only generate num after user gives a valid input
    let rng: i32 = rng().random_range(1..10);

    // print end message
    println!("You guessed: {}, the number was {}.\nYou {}",
        input_num.unwrap(),
        rng,
        // use a match to output Win or Loss
        match input_num == Some(rng) {true => "Win", false => "Lose"}
    );
    
}
