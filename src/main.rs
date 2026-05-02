//guessing game
/*
    random from 1 to 100
*/

use rand::Rng;
use std::io;
fn main() {
    // it generates number from 1(inclusive) 101(exclude) [ 1 , 101 )
    let random_number = rand::thread_rng().gen_range(1..101);

    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("err");
        //converting string to input by trim and parse (gives ok and error of result enum)
        let input: i32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number");
                return;
            }
        };

        if input > random_number {
            println!("Too high");
            continue;
        } else if input < random_number {
            println!("Too low");
            continue;
        } else {
            println!("YAyayaya you found the number : {}", random_number);
            break;
        }
    }
}
