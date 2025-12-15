use std::collections::HashMap;

pub fn group_anagrams(vec: Vec<String>) -> Vec<Vec<String>>  {
    let mut map:HashMap<String, Vec<String>> = HashMap::new();
    for anagram in vec {
        let mut anagram_vec = anagram.chars().collect::<Vec<char>>();
        anagram_vec.sort_unstable();
        let key:String = anagram_vec.into_iter().collect::<String>();
        map.entry(key).or_insert_with(Vec::new).push(anagram);
    }
    map.into_iter().map(|(_, v)| v).collect::<Vec<Vec<String>>>()
}

// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     #[test]
//     fn group_anagrams_test() {
//         struct TestCase {
//             name: &'static str,
//             input: Vec<String>,
//             want: Vec<Vec<String>>,
//         }
//
//         // let cases = vec![];
//     }
// }