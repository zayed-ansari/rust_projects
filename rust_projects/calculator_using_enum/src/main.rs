enum Operation {
    Add(f32, f32),
    Sub(f32, f32),
    Mult(f32, f32),
    Div(f32, f32),
}

use std::io::{Write, stdin, stdout};


fn main() {
    loop{

        let mut s: String = String::new();
        println!("Please choose your operation(add / sub/ mul/ div/ exit");
        let _= stdout().flush();
        stdin().read_line(&mut s).expect("Failed to read!");
        if s.trim() == "exit"{
             break;
        }

        let mut input_1  = String::new();
        println!("Enter the first number: ");
        stdin().read_line(&mut input_1).expect("Failed to read!");

        let num_1:f32 = input_1.trim().parse().expect("Enter a valid number");

        let mut input_2  = String::new();
        println!("Enter the second number: ");
        stdin().read_line(&mut input_2).expect("Failed to read!");

        let num_2:f32 = input_2.trim().parse().expect("Enter a valid number");

        let operation = match  s.trim(){
            "add" => Operation::Add(num_1, num_2),
            "sub" => Operation::Sub(num_1, num_2),
            "mul" => Operation::Mult(num_1, num_2),
            "div" => {
                if num_2 == 0.0{
                    println!("Cannot divide by 0");
                    continue;
                }
                {
                    Operation::Div(num_1, num_2)
                }
            },
            _ => {println!("Enter a valid operation");
                continue;
            }
        }; 
         let result = do_operation(operation);
         println!("{}", result);

        }
           


    }

fn do_operation(operation: Operation) -> f32{
    match operation {
        Operation::Add(a,b ) => a+b,
        Operation::Sub(a,b ) => a-b,
        Operation::Mult(a,b ) => a*b,
        Operation::Div(a,b ) => a/b,
    }
}