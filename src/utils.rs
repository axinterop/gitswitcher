
pub fn digits_num(number: i32) -> i32 {
    if number == 0 {
        return 1;
    }

    let mut count = 0;
    let mut t = number;
    while t != 0 {
        t /= 10;
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::digits_num;

    #[test]
    pub fn check_digits_num() {
        assert!(digits_num(0) == 1);
        assert!(digits_num(1) == 1);
        assert!(digits_num(2) == 1);

        assert!(digits_num(-1) == 1);

        assert!(digits_num(12) == 2);
        assert!(digits_num(20) == 2);

        assert!(digits_num(123) == 3);

        assert!(digits_num(1234) == 4);
    }
}
