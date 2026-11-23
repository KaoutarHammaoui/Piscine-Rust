pub enum Security {
    Unknown,
    Message,
    Warning,
    NotFound,
    UnexpectedUrl,
}

pub fn fetch_data(server: Result<&str, &str>, security_level: Security) -> String {
    match server {
        Ok(data) => {
            match security_level {
                Security::UnexpectedUrl => panic!("{}", data),
                _ => String::from(data),
            }
        }
        Err(error) => {
            match security_level {
                Security::Unknown =>Err(error).unwrap(),
                Security::Message => panic!("ERROR: program stops"),
                Security::Warning => String::from("WARNING: check the server"),
                Security::NotFound => format!("Not found: {}", error),
                Security::UnexpectedUrl => String::from(error),
            }
        }
    }
}
