mod bmicalc;
use std::{io};

use crate::bmicalc::{Calc, FinalCalc, Gender};

fn main() {
    let mut input_gender: String = String::new();
    let mut weight: String = String::new();
    let mut height: String = String::new();
    let mut age: String = String::new();
    println!("Enter gender: ");
    io::stdin()
        .read_line(&mut input_gender)
        .expect("error?");
    println!("Enter weight: ");
    io::stdin()
        .read_line(&mut weight)
        .expect("error?");
    println!("Enter height: ");
    io::stdin()
        .read_line(&mut height)
        .expect("error?");
    println!("Enter age: ");
    io::stdin()
        .read_line(&mut age)
        .expect("error?");

    let input_gender: &str = input_gender.trim();
    let gender: Gender = match Gender::from_string(input_gender) {
        None => { println!("Not a valid gender!"); return; }
        Some(str) => str
    };

    let weight: f32 = match weight.trim().parse() {
        Err(_) => { println!("Not a number!"); return; }
        Ok(n) => n
    };

    let height: f32 = match height.trim().parse() {
        Err(_) => { println!("Not a number!"); return; }
        Ok(n) => n
    };

    let age: u8 = match age.trim().parse() {
        Err(_) => { println!("Not a number!"); return; }
        Ok(n) => n
    };

    let mut c: FinalCalc = FinalCalc {
        gender,
        weight,
        height,
        age,
        calc: Calc {
            bmi: 0 as f32,
            bmr: 0 as f32
        }
    };

    c.calc_bmi();
    c.calc_bmr();

    println!("BMI: {}", c.calc.bmi);
    println!("BMR: {}", c.calc.bmr);

}
