fn main() {
    println!("Grade Calculator");
    println!("Enter your grades to calculate your average");

    let variable_1: i32 = 69;   //grade 2
    let variable_2: i32 = 99;   //grade 1
    let variable_3: i32 = 66;   //grade 3

    println!(" Grade 1: {} ", variable_2);
    println!(" Grade 2: {} ", variable_1);
    println!(" Grade 3: {} ", variable_3);

    if calculate_average(variable_2, variable_1, variable_3){

        if (calculate_average >= 90.0) {
            println!("Well done!");
        }
    }

}

fn calculate_average(param1: i32, param2: i32, param3: i32) -> f64 {
    let sum = param1 + param2 + param3;
    sum as f64 / 3.0
} 
