pub fn talking(text: &str) -> &str {
    let qst = text.trim().ends_with('?');
    let upper = text
        .chars().any(|c| c.is_ascii_alphabetic()) &&
        text.chars().filter(|c| c.is_ascii_alphabetic())
        .all(|c| c.is_ascii_uppercase());

    if text.trim().is_empty() {
        return "Just say something!";
    } else if qst && upper {
        return "Quiet, I am thinking!";
    } else if upper {
        return "There is no need to yell, calm down!";
    }else if qst{
        return "Sure.";
    } else {
        return "Interesting";
    }
}
