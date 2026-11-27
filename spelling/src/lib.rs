const ONES: [&str; 20] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen",
    "nineteen",
];
const TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

pub fn spell(n: u64) -> String {
    match n {
        0..=19 => ONES[n as usize].to_string(),
        20..=99 => match n % 10 {
            0 => TENS[(n / 10) as usize].to_string(),
            r => format!("{}-{}", TENS[(n / 10) as usize], ONES[r as usize]),
        },
        _ => {
            let (unit, name) = if n >= 1_000_000 {
                (1_000_000, "million")
            } else if n >= 1000 {
                (1000, "thousand")
            } else {
                (100, "hundred")
            };
            let head = format!("{} {}", spell(n / unit), name);
            match n % unit {
                0 => head,
                r => format!("{} {}", head, spell(r)),
            }
        }
    }
}