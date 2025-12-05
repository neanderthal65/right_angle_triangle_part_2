use std::io;
/********************************************************************** */
fn right_angle_triangle(opposite: f64, adjacent: f64) -> f64 {
    (opposite.powi(2) + adjacent.powi(2)).sqrt()
}// calculate hypotenuse using Pythagorean theorem
//********************************************************************** */

fn main() {


    //*********************** */ get opposite side from user ***/
    println!("Enter the opposite side of the triangle:");
    let mut input = String::new();// create a new mutable string to hold user input
    io::stdin().read_line(&mut input).expect("Failed to read input");// read user input

    // parse the string into a number
    match input.trim().parse::<f64>() {
        Ok(num) => {
            let opposite = num;

            //*************************************************************** **/

            //************************** */ get adjacent side from user ***********/

            println!("Enter the adjacent side of the triangle:");
            input.clear(); // clear the previous input
            io::stdin().read_line(&mut input).expect("Failed to read input");

            // parse the string into a number
            match input.trim().parse::<f64>() {
                Ok(num) => {
                    let adjacent = num;
                    //****************************************************************************** */

                    let hypotenuse = right_angle_triangle(opposite, adjacent);// call the function to calculate hypotenuse
                    println!("The length of the hypotenuse of the  right-angled triangle is: {}", hypotenuse);
                }
                Err(_) => println!("Please enter a valid number for the adjacent side."),// handle parse error for adjacent side
            }
        }
        Err(_) => println!("Please enter a valid number for the opposite side."),// handle parse error for opposite side
    }

} // end of main function
