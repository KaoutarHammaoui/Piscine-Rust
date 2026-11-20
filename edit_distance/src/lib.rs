pub fn edit_distance(source: &str, target: &str) -> usize {
    let vs:Vec <char> = source.chars().collect();
    let vt:Vec <char> =target.chars().collect();
    let mut dp=vec![vec![0;vt.len()+1];vs.len()+1];

    for i in 0..=vs.len(){dp[i][0]=i;}
    for j in 0..=vt.len(){dp[0][j]=j;}

    for i in 1..=vs.len(){
        for j in 1..=vt.len(){
            let idk=(vs[i-1]!= vt[j-1]) as usize;
            dp[i][j]=(dp[i-1][j]+1).min(dp[i][j-1]+1).min(dp[i-1][j-1]+idk);
        }
    }
    dp[vs.len()][vt.len()] 
}

//ts necessary 2 work with Levenshtein distance cuz it allows
//(insertions, deletions and/or substitutions), kaynen other algos if u wanna take a look
//https://en.wikipedia.org/wiki/Edit_distance search n Types of edit distance
//nd ur gonne find the differences