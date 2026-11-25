use edit_distance::edit_distance;

pub fn expected_variable(cmp: &str, expected: &str) -> Option<String> {
    fn is_snake(s: &str) -> bool {
        !s.is_empty() &&
            s.chars().all(|c| (c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
    }

    fn is_camel(s: &str) -> bool {
        !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric())
    }
    let cmp_l = cmp.to_lowercase();
    let exp_l = expected.to_lowercase();
    
        if !is_camel(cmp) && !is_snake(&cmp_l) {
            return None;
        }

    let dst = edit_distance(&cmp_l, &exp_l);
    let ln = exp_l.chars().count();

    let sim = (((ln.saturating_sub(dst) as f64) / (ln as f64)) * 100.0).round() as usize;

    if sim > 50 {
        Some(format!("{}%", sim))
    } else {
        None
    }
}
