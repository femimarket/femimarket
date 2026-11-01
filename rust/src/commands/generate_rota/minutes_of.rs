pub(super) fn minutes_of(text: &str) -> Option<u32> {
    let mut minutes = 0u32;
    let mut number = 0u32;
    let mut digits = false;
    for character in text.trim().chars() {
        match character.to_digit(10) {
            Some(digit) => {
                number = number * 10 + digit;
                digits = true;
            }
            None => match character {
                'h' if digits => {
                    minutes += number * 60;
                    number = 0;
                    digits = false;
                }
                'm' if digits => {
                    minutes += number;
                    number = 0;
                    digits = false;
                }
                _ => return None,
            },
        }
    }
    match digits {
        true => None,
        false => Some(minutes),
    }
}
