fn parse_sum(mut arg: &str, delims: &[&str]) -> i64 {
    let mut sum = 0i64;
    loop {
        delims
            .iter()
            .for_each(|d| {
                match arg.find(*d) {
                    Some(i) => {
                        let val  = arg[..i].parse::<i64>().unwrap();
                        sum = 
                        match val {
                            n if n < 0 => panic!("No negative numbers allowed!"),
                            0..=1000 => sum + val,
                            _ => sum
                        };
                        arg = &arg[i+d.len()..];
                    },
                    None => {},
                }
        });

        if delims.iter().all(|d| !arg.contains(d)) {
            sum += arg.parse::<i64>().unwrap();
            return sum;
        }
    }
}

fn parse_delims(line: &str) -> Vec<&str> {
    if !line.contains("[") {
        return vec![line];
    }

    let mut delims = Vec::<&str>::new();
    let mut open = false;
    let mut start = 0usize;

    for (i, c) in line.char_indices() {
        if i >= line.len() {
            if open {
                panic!("Missing closing ']' parenthesis.")
            }
            return delims;
        }
        if open {
            match c {
                '[' => {
                    panic!("Missing closing ']' parenthesis")
                },
                ']' => {
                    delims.push(&line[start+1..i]);
                    open = false;
                },
                _ => {}
            }
        }
        else {
            match c {
                '[' => {
                    start = i;
                    open = true;
                },
                ']' => {
                    panic!("Missing opening '[' parenthesis");
                },
                _ => {}
            }
        }
    }

    delims
}

pub fn calculate(mut arg: &str) -> i64 {
    if arg.is_empty() {
        return 0;
    }
    match arg.parse::<i64>() {
        Ok(value @ 0..=1000) => return value,
        Ok(1001..) => return 0,
        Ok(_) => panic!("No negatives allowed!"),
        Err(_) => {},
    }

    let delims: Vec<&str> = 
    match arg.find("\n") {
        Some(ind) => {
            /* Tu trzeba ogarnąć żeby parsować [] */
            if arg[..ind].parse::<i64>().is_err() {
                let d = parse_delims(&arg[..ind]);
                arg = &arg[ind+1..];
                d
            }
            else {
                vec![",", "\n"]
            }
        },
        None => vec![",", "\n"],
    };

    parse_sum(arg, &delims)
}

#[cfg(test)]
mod tests {
    use rstest::*; /* Biblioteka do pisania testów */
    use super::*;

    #[test]
    fn calculate_empty_str_returns_zero() {
        let result = calculate("");
        assert_eq!(result, 0);
    }

    #[rstest]
    #[case("123")]
    #[case("742")]
    fn calculate_single_number_returns_val(#[case] input: &str) {
        let result = calculate(input);
        let expected = input.parse::<i64>().unwrap();
        assert_eq!(result, expected);
    }

    #[rstest]
    #[case("899", "984")]
    #[case("42", "572")]
    fn calculate_two_vals_comma_delimited_return_sum(#[case] a: &str, #[case] b: &str) {
        let left = a.parse::<i64>().unwrap();
        let right = b.parse::<i64>().unwrap();
        let expected = left + right;
        let result = calculate(format!("{},{}", a, b).as_ref());
        assert_eq!(result, expected);
    }

    #[rstest]
    #[case("631", "86")]
    #[case("42", "572")]
    fn calculate_two_vals_newline_delimited_return_sum(#[case] a: &str, #[case] b: &str) {
        let left = a.parse::<i64>().unwrap();
        let right = b.parse::<i64>().unwrap();
        let expected = left + right;
        let result = calculate(format!("{}\n{}", a, b).as_ref());
        assert_eq!(result, expected);
    }

    #[rstest]
    #[should_panic]
    #[case("-42", "634")]
    fn calculate_two_vals_negative_should_panic(#[case] a: &str, #[case] b: &str) {
        let _ = calculate(format!("{}\n{}", a, b).as_ref());
    }

    #[rstest]
    #[should_panic]
    #[case("-572")]
    #[should_panic]
    #[case("-1")]
    fn calculate_single_negative_value_should_panic(#[case] input: &str) {
        let _ = calculate(input);
    }

    #[rstest]
    #[case("1001")]
    #[case("42623")]
    fn calculate_single_greater_than_1000_is_ignored(#[case] input: &str) {
        let result = calculate(input);
        assert_eq!(result, 0);
    }

    #[rstest]
    #[case("2000", "500")]
    fn calculate_greater_than_1000_is_ignored(#[case] a: &str, #[case] b: &str) {
        let result = calculate(format!("{},{}", a, b).as_ref());
        assert_eq!(result, b.parse::<i64>().unwrap());
    }

    #[rstest]
    #[case("#", "43", "500")]
    #[case("h", "12", "45")]
    fn calculate_single_char_delimiter_returns_sum(#[case] delim: &str, #[case] a: &str, #[case] b: &str) {
        let result = calculate(format!("{delim}\n{a}{delim}{b}").as_ref());
        assert_eq!(result, a.parse::<i64>().unwrap() + b.parse::<i64>().unwrap());
    }

    #[rstest]
    #[case("#abs", "43", "500")]
    #[case("delim", "12", "45")]
    fn calculate_multiple_char_delimiter_returns_sum(#[case] delim: &str, #[case] a: &str, #[case] b: &str) {
        let result = calculate(format!("{delim}\n{a}{delim}{b}").as_ref());
        assert_eq!(result, a.parse::<i64>().unwrap() + b.parse::<i64>().unwrap());
    }

    #[rstest]
    #[case(&["$$", "abc"], "43", "21")]
    #[case(&["x", " # "], "12", "33")]
    fn calculate_many_defined_delimiters_return_sum(#[case] delims: &[&str], #[case] a: &str, #[case] b: &str) {
        let delim_str = delims
            .iter()
            .map(|d| format!("[{d}]"))
            .collect::<Vec<String>>()
            .join("");

        let input = format!("{delim_str}\n{a}{}{b}{}{a}", delims[0], delims[1]);
        let result = calculate(&input);
        let a_int = a.parse::<i64>().unwrap();
        let b_int = b.parse::<i64>().unwrap();
        
        assert_eq!(result, a_int + b_int + a_int);
    }
}
