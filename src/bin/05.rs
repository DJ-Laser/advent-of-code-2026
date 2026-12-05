use std::{collections::HashSet, ops::ControlFlow};

advent_of_code::solution!(5);

#[derive(Clone, Copy)]
enum ButtonCode {
    Append(char),
    Mul(u64),
    Div(u64),
    Replace(char, char),
    Octal,
    Backspace,
}

fn parse_input(input: &str) -> Vec<ButtonCode> {
    input
        .split_ascii_whitespace()
        .map(|button| {
            let code = button.trim_prefix('[').trim_suffix(']');
            if code == "oct" {
                ButtonCode::Octal
            } else if code == "bksp" {
                ButtonCode::Backspace
            } else if let Some(digit) = code.strip_prefix("*") {
                ButtonCode::Mul(digit.parse().unwrap())
            } else if let Some(digit) = code.strip_prefix("/") {
                ButtonCode::Div(digit.parse().unwrap())
            } else {
                let first_digit = code.chars().next().unwrap();

                if let Some(second_digit) = code.chars().nth(3) {
                    ButtonCode::Replace(first_digit, second_digit)
                } else {
                    ButtonCode::Append(first_digit)
                }
            }
        })
        .collect()
}

fn apply_button(displayed: u64, button: &ButtonCode, truncate: bool) -> ControlFlow<(), u64> {
    let new_displayed = match *button {
        ButtonCode::Append(c) => {
            let mut new_displayed = displayed.to_string();
            new_displayed.push(c);

            new_displayed
        }
        ButtonCode::Mul(x) => (displayed * x).to_string(),
        ButtonCode::Div(x) => (displayed / x).to_string(),
        ButtonCode::Replace(a, b) => {
            let b_str = b.to_string();
            displayed.to_string().replace(a, &b_str)
        }
        ButtonCode::Octal => {
            let new_displayed = format!("{displayed:o}");

            new_displayed
        }
        ButtonCode::Backspace => {
            let mut new_displayed = displayed.to_string();
            new_displayed.pop();

            if new_displayed.is_empty() {
                "0".into()
            } else {
                new_displayed
            }
        }
    };

    if truncate && new_displayed.len() > 4 {
        ControlFlow::Break(())
    } else {
        ControlFlow::Continue(new_displayed.parse().unwrap())
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_input(input);

    let mut numbers: HashSet<u64> = HashSet::new();

    for button1 in buttons.iter() {
        let ControlFlow::Continue(disp1) = apply_button(0, button1, false) else {
            continue;
        };
        numbers.insert(disp1);

        for button2 in buttons.iter() {
            let ControlFlow::Continue(disp2) = apply_button(disp1, button2, false) else {
                continue;
            };
            numbers.insert(disp2);

            for button3 in buttons.iter() {
                let ControlFlow::Continue(disp3) = apply_button(disp2, button3, false) else {
                    continue;
                };
                numbers.insert(disp3);
            }
        }
    }

    Some(numbers.into_iter().sum())
}

fn find_button_combinations(value: u64, buttons: &[ButtonCode], numbers: &mut HashSet<u64>) {
    for button in buttons {
        let ControlFlow::Continue(new_value) = apply_button(value, button, true) else {
            continue;
        };

        if numbers.insert(new_value) {
            find_button_combinations(new_value, buttons, numbers);
        }
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse_input(input);

    let mut numbers: HashSet<u64> = HashSet::new();

    find_button_combinations(0, &buttons, &mut numbers);

    Some(numbers.into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
