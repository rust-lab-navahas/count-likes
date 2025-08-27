const SHEEP_ARRAY: &[bool] = &[
    true, true, true, false, true, true, true, true, true, false, true, false, true, false, false,
    true, true, true, true, true, false, false, true, true,
];

trait CountU8<T> {
    fn count_u8(self) -> u8;
    fn add_one(self) -> T;
    fn hello_world(self) -> &'static str;
}

impl<I> CountU8<u8> for I
where
    I: Iterator,
{
    fn count_u8(self) -> u8 {
        self.count() as u8
    }

    fn add_one(self) -> u8 {
        (self.count() + 1) as u8
    }

    fn hello_world(self) -> &'static str {
        "hello world!"
    }
}

fn count_sheep(sheep: &[bool]) -> u8 {
    sheep.into_iter().filter(|&l| *l).count_u8()
}

fn add_sheep(sheep: &[u8]) -> u8 {
    sheep.into_iter().add_one()
}

fn main() {
    let sheep_count = count_sheep(SHEEP_ARRAY);
    println!("{}", sheep_count);

    let arr = [1, 2, 3];
    add_sheep(&arr);
    let v = arr.into_iter().hello_world();
    println!("{}", v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_01() {
        assert_eq!(count_sheep(&[false]), 0);
    }

    #[test]
    fn test_02() {
        assert_eq!(count_sheep(&[true]), 1);
    }

    #[test]
    fn test_03() {
        assert_eq!(count_sheep(&[true, false]), 1);
    }
}
