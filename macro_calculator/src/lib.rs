use json::JsonValue;

pub struct Food {
    pub name: String,
    pub calories: (String, String),
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64,
}

pub fn calculate_macros(foods: &[Food]) -> json::JsonValue {
    let mut cal=0.0;
    let mut carbs=0.0;
    let mut pro=0.0;
    let mut fats=0.0;

    for f in foods{
        let c=f.calories.1.trim_end_matches("kcal").parse::<f64>().unwrap();
        cal+=c * f.nbr_of_portions;
        carbs+= f.carbs * f.nbr_of_portions;
        pro+=f.proteins * f.nbr_of_portions;
        fats+= f.fats * f.nbr_of_portions;
    }
    let cal= (cal*100.0).round()/100.0;
    let carbs= (carbs*100.0).round()/100.0;
    let pro=  (pro*100.0).round()/100.0;
    let fats=  (fats*100.0).round()/100.0;

    json::object!{
        "cals" =>cal,
        "carbs"=>carbs,
        "proteins" =>pro,
        "fats" => fats
    }
}
