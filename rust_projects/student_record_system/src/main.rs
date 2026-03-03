struct Student{
    name: String,
    marks: Vec<i32>,
}

impl Student{
    fn average(&self) -> f32{
        let sum: i32 = self.marks.iter().sum();
        sum as f32 / self.marks.len() as f32
    }
}
use std::io::{Write, stdin, stdout};
fn main() {

    let mut stud_name: String = String::new();
    println!("Enter student name: ");
    let _= stdout().flush();
    stdin().read_line(&mut stud_name).expect("Failed to read!");

    let mut input_marks: String = String::new();
    println!("Enter marks seperated by space: ");
    stdin().read_line(&mut input_marks).expect("Failed to read");


    let stud_marks:Vec<i32> = input_marks.trim().split_whitespace().map(|x| x.parse().expect("Enter a valid number")).collect() ;
    let student_1 = Student{
        name: stud_name.trim().to_string(),
        marks: stud_marks,
    };

    println!("Name: {:?}", student_1.name);
    println!("Marks: {:?}", student_1.marks);
    println!("Average Marks: {:?}", student_1.average());
    let grade_marks= student_1.average();
    match grade_marks{
            
        g if grade_marks>=90.0  => println!("Grade: A"),
        g if grade_marks>=75.0  => println!("Grade: B"),
        g if grade_marks>=60.0  => println!("Grade: C"),
        _ => println!("Grade: F")
    };
}

