use std::io;

fn main() {
    
    'main: loop {
        let mut temp = String::new();
        
        println!("How many degrees?");

        io::stdin()
            .read_line(&mut temp)
            .expect("Failed to read line");

        let temp = match temp.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("What are you converting to? (`c` or `f`)");
        
        loop {
            let mut scale = String::new();
            io::stdin()
                    .read_line(&mut scale)
                    .expect("Failed to read line");
                    
            scale = match scale.trim().parse() {
                Ok(s) => s,
                Err(_) => continue,
            };
        
            if scale == "c" {
                println!("That's {} in Celcius.", f_to_c(temp));
                break 'main;
            } 
            if scale == "f" {
                println!("That's {} in Fahrenheit.", c_to_f(temp));
                break 'main;
            } else {
                println!("Valid options are `c` and `f`. Entered: {scale}");
            }
        }
        }
    
}

fn f_to_c(temp: f32) -> f32 {
    (temp - 32.0 )/ 1.8
}

fn c_to_f(temp: f32) -> f32 {
    (temp * 1.8) + 32.0
}
