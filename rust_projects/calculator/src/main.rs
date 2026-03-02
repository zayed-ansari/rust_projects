fn main(){
  
    use std::io::{stdin, stdout, Write};
loop {
    

    //input for choice 
    let mut s = String::new();
    println!("Please enter your choice\n1 -> Addtion\n2 -> Subtraction\n3 -> Divsion  \n4-> Multiplication\n5 -> Power\n  ");
    let _=stdout().flush();
    stdin().read_line(&mut s).expect("Faield to read!");


    let mut input_1: String = String::new();
    println!("Enter the first number: ");
    stdin().read_line(&mut input_1).expect("Failed to read");

    let num_1:i32 = input_1.trim().parse().expect("Please enter a valid number\n");

    let  mut input_2 = String::new();
    println!("Enter the second number: ");
    stdin().read_line(&mut input_2).expect("Faield to read!");

    let num_2:i32 = input_2.trim().parse().expect("Please enter a valid number\n");

    let choice = s.trim();
    num_analyzer(num_1, num_2, choice);
}
}

fn num_analyzer(num_1:i32, num_2:i32, choice: &str){
   
    match  choice {
        "1" => println!("\nAddition of {} & {} is {}\n\n",num_1, num_2, num_1 + num_2),
        "2" => println!("\nSubtraction of {} & {} is {}\n",num_1, num_2, num_1 - num_2),

        "3" => {
            if num_2 ==0{
                println!("\nCannot divide by 0!\n");
            }
            else{
            println!("\nDivsion of {} by {} is {}\n",num_1, num_2, num_1 / num_2);
            }
        }
        "4" => println!("\nMultiplication of {} by {} is {}\n",num_1, num_2, num_1 * num_2),
        "5" => println!("{}", num_1 ^ num_2),
        _ => println!("Invalid choice\n"),
    }
}
