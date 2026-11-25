use edit_distance::edit_distance;
use inflections::case::{is_camel_case, is_snake_case};

pub fn expected_variable(cmp: &str, expected: &str) ->Option<String> { 
    let is_camel=is_camel_case(cmp);
    let is_snake=is_snake_case(&cmp.to_lowercase());

    if !is_camel && !is_snake {
        return None
    }
    let cmp_l=cmp.to_lowercase();
    let exp_l= expected.to_lowercase();

    let dst=edit_distance(&cmp_l, &exp_l);
    let ln= exp_l.chars().count();

    let sim=((ln.saturating_sub(dst) as f64/ln as f64)* 100.0).round() as usize;

    if sim>50{
        Some(format!("{}%",sim))
    }else{
        None
    }
}