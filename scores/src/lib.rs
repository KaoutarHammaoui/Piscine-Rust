pub fn score(score: &str) ->u64{
    let mut co=0;
    let v:Vec<char>= score.to_string().to_uppercase().chars().collect();
    for c in v{
        let mut mt=0;
        match c{
         'A' |'E'| 'I'| 'O'| 'U'| 'L'| 'N'| 'R'|'S'|'T' =>mt=1,
            'D' | 'G' =>mt=2,
            'B'| 'C'| 'M'| 'P' =>mt=3,
            'F'| 'H'| 'V' |'W'| 'Y' =>mt=4,
            'K' => mt=5,
            'J'| 'X'=> mt=8,
            'Q'| 'Z' =>mt=10,
            _ => mt=0,
        }
        co+=mt;
            
    }
    co
}