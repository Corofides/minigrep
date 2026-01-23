


// the rust book just kind of drops thie impl return thing on you.
pub fn search<'a>(query: &'a str, contents: &'a str) -> impl Iterator<Item = &'a str> {
   
    contents
        .lines()
        .filter(move |line| line.contains(query))
        //.collect()

}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> impl Iterator<Item = &'a str> {


    contents
        .lines()
        // I wanted to use a map but it kept complaining about the type
        // I'm not sure if that's because it's converting it or if
        // there's a way around this?
        .filter(move |line| {
            let query = &query.to_lowercase();
            line.to_lowercase().contains(query)
        })
        //.collect()

}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive
Pick three.
Duct tape.";

        let search_results: Vec<&str> = search(query, contents).collect();

        assert_eq!(vec!["safe, fast, productive"], search_results);
        //assert_eq!(vec!["safe, fast, productive"], search(query, contents));

    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "#
Rust:
safe, fast, productive
Pick three.
Trust me.";

        let search_results: Vec<&str> = search_case_insensitive(query, contents).collect();

        assert_eq!(vec!["Rust:", "Trust me."], search_results);
    }
}
