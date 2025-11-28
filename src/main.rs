use std::{
    num::{IntErrorKind, ParseIntError},
    time,
};

mod traits;
use crate::traits::i_traits;

fn main() {
    //variabili_immutabili();
    //la_option();
    //il_result();
    //la_unwrap();
    //il_borrowing();
    //zero_cost_abstraction();
    //i_traits();
}

fn variabili_immutabili() {
    let a = 10;
    //a = 12;

    let mut b = 10;
    b = 12;
}

fn la_option() {
    let a: Option<i32> = Some(10);
    let b: Option<i32> = None;

    let c: i32 = match a {
        Some(value) => value,
        None => panic!(),
    };

    let c = b.unwrap();
}

fn il_result() {
    let res: Result<i32, ParseIntError> = "1".parse::<i32>();

    match res {
        Ok(val) => println!("valore: {}", val),
        Err(err) => {
            println!("errore {:?}", err);
            panic!();
        }
    };

    //res.unwrap();
}

fn la_unwrap() {
    let value = "abc".parse::<i32>().unwrap();

    let value = "abc"
        .parse::<i32>()
        .expect("Hai parsato una stringa invece di un i32");

    let value = "abc".parse::<i32>().unwrap_or(0);

    let value = "abc".parse::<i32>().unwrap_or_default();

    let value = "abc".parse::<i32>().unwrap_or_else(|e| {
        match e.kind() {
            IntErrorKind::Empty => println!("Stringa vuota!"),
            IntErrorKind::InvalidDigit => println!("Stringa non contiene un numero!"),
            _ => println!("Errore non specificato"),
        }
        0
    });

    println!("{}", value);
}

fn il_borrowing() {
    // let valore_immutabile = String::from("ciao");

    // let consumato = valore_immutabile;

    // let borrow1 = &valore_immutabile;
    // let borrow2 = &valore_immutabile;
    // println!("borrow1: {}, borrow2: {}", borrow1, borrow2);

    // let mut valore_mutabile = 10;

    // let borrow3 = &mut valore_mutabile;
    // let borrow4 = &mut valore_mutabile;

    // println!("borrow3: {}, borrow4: {}", borrow3, borrow4);
}

fn zero_cost_abstraction() {
    let duration = time::Instant::now();

    let sum: u64 = (1..=1_000_000_000)
        .filter(|x| x % 2 == 0)
        .map(|x| x * 3)
        .sum();

    println!("La funzione ha impiegato {:?}", duration.elapsed());
    println!("Somma {}", sum);
}
