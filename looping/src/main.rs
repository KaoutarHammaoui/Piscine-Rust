use std::io;

fn main() -> io::Result<()>{
    let mut tries=0;
    let mut inp= String::new();

    loop{
        println!("{}","I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?");
        io::stdin().read_line(&mut inp)?;
        tries+=1;
        if inp.trim()=="The letter e"{
            println!("Number of trials: {}",tries);
            break;
        }
        inp.clear();
    }
    Ok(())
}
