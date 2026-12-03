use std::io;

fn main() {
    loop {
        let mut number = String::new();

        println!("Fib?");

        io::stdin()
            .read_line(&mut number)
            .expect("Failed to read line");
        
        let number: u32 = match number.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("The answer is {}", fib(number));
        break;
    }

}

fn fib(i: u32) -> u32 {
    if i == 0 || i == 1 {
        return i;
    } else {
        fib(i -1) + fib(i - 2)
    }
}
