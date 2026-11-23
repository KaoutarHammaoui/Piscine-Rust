use std::{collections::HashMap, num::ParseFloatError};

pub struct Flag {
    pub short_hand: String,
   pub long_hand: String,
   pub desc: String,
}

impl Flag {
    pub fn opt_flag<'a>(name: &'a str, d: &'a str) -> Self {
        Self{
            short_hand: format!("-{}",name.chars().next().unwrap()),
            long_hand:format!("--{}",name),
            desc:d.to_string(),
        }
    }
}

pub type Callback = fn(&str, &str) -> Result<String, ParseFloatError>;

pub struct FlagsHandler {
    pub flags: HashMap<String, Callback>,
}

impl FlagsHandler {
    pub fn add_flag(&mut self, flag: Flag, func: Callback) {
        self.flags.insert(flag.short_hand,func);
        self.flags.insert(flag.long_hand,func);
    }

    pub fn exec_func(&self, input: &str, argv: &[&str]) -> Result<String, String> {
        let cl= self.flags.get(input).ok_or("Flag not found")?;

        if argv.len()<2{
            return Err("Not enough args".to_string());
        }
        cl(argv[0], argv[1]).map_err(|r| r.to_string())
    }
}

pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    let fst= a.parse::<f64>()?;
        let nd= b.parse::<f64>()?;
  Ok((fst/nd).to_string())
}

pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
       let fst= a.parse::<f64>()?;
        let nd= b.parse::<f64>()?;
  Ok((fst%nd).to_string())
}

