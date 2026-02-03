use std::io;
fn main() {
    println!("Would you like to use the calculator");
    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("Not a valid input");

    let choice: u8 = choice.trim().as_bytes()[0];

    if choice == b'y' || choice == b'Y'{
        calculator();           
    } else {
        return;
    }
}   

pub fn calculator(){
    loop{
        println!("Input first number");
        let mut f1 = String::new();
        io::stdin().read_line(&mut f1).expect("Invalid input");
        
        let f1 : f64 = f1.trim().parse().expect("Enter a number");
        println!("Input second number");
        let mut f2 = String::new();
        io::stdin().read_line(&mut f2).expect("Invalid input");
        let f2 : f64 = f2.trim().parse().expect("Enter a number");

        println!("Input operation (+, -, *, /, %)");
        let mut operation = String::new();
        io::stdin().read_line(&mut operation).expect("Not a valid input");
        
        let operation: u8 = operation.trim().as_bytes()[0];

        let ans = match operation{
            b'+' => f1+f2,
            b'-' => f1-f2,
            b'*' => f1*f2,
            b'/' => f1/f2,
            b'%' => f1%f2,
            _ => {
                println!("Not a valid operation");
                continue;
            }
        };

        println!("The answer is {ans}");
    }
}
