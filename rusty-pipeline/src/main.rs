fn calculate(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("Hello, github actinos, Run tests");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculation() {
        assert_eq!(calculate(2, 3), 5);
    }
}
