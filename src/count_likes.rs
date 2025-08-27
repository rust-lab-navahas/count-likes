// You probably know the "like" system from Facebook and other pages. People can "like" blog posts,
// pictures or other items. We want to create the text that should be displayed next to such an
// item. Implement the function which takes an array containing the names of people that like an
// item. It must return the display text as shown in the examples:
/*
  []                                -->  "no one likes this"
  ["Peter"]                         -->  "Peter likes this"
  ["Jacob", "Alex"]                 -->  "Jacob and Alex like this"
  ["Max", "John", "Mark"]           -->  "Max, John and Mark like this"
  ["Alex", "Jacob", "Mark", "Max"]  -->  "Alex, Jacob and 2 others like this"
  Note: For 4 or more names, the number in "and 2 others" simply increases.
*/

pub fn main_likes(names: &[&str]) -> String {
    match names {
        [] => "no one likes this".to_owned(),
        [a] => format!("{a} likes this"),
        [a, b] => format!("{a} and {b} like this"),
        [a, b, c] => format!("{a}, {b} and {c} like this"),
        _ => format!("{}, {} and {} others like this", names[0], names[1], names.len() - 2),
    }
}

fn likes(names: &[&str]) -> String {
    //let n_iter = names.into_iter().count();
    let n_iter = names.iter().count();
    let msg = match n_iter {
        n if n == 0 => String::from("no one likes this"),
        n if n == 1 => {
            format!("{} likes this", names[0])
        }
        n if n == 2 => {
            format!("{} and {} like this", names[0], names[1])
        }
        n if n == 3 => {
            format!("{}, {} and {} like this", names[0], names[1], names[2])
        }
        n if n > 3 => {
            format!("{}, {} and {} others like this", names[0], names[1], n - 2)
        }
        _ => panic!(),
    };
    msg
}

fn main() {
    likes(&["Jacob", "Alex"]);
}

#[cfg(test)]
mod tests {
    use super::likes;

    #[test]
    fn example_tests() {
        assert_eq!(likes(&[]), "no one likes this");
        assert_eq!(likes(&["Peter"]), "Peter likes this");
        assert_eq!(likes(&["Jacob", "Alex"]), "Jacob and Alex like this");
        assert_eq!(
            likes(&["Max", "John", "Mark"]),
            "Max, John and Mark like this"
        );
        assert_eq!(
            likes(&["Alex", "Jacob", "Mark", "Max"]),
            "Alex, Jacob and 2 others like this"
        );
    }
}
