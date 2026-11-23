#[derive(Debug, PartialEq)]
pub struct CipherError {
    pub expected: String,
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {
    let mut cp = String::new();
    for o in original.chars() {
        if o.is_lowercase() {
            let a = (219 - o as u8) as char;
            cp.push(a);
        } else if o.is_uppercase() {
            let b = (155 - o as u8) as char;
            cp.push(b);
        } else {
            cp.push(o);
        }
    }
    if cp == ciphered {
        Ok(())
    } else {
        Err(CipherError { expected: cp })
    }
}
