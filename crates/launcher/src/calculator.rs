//! A small arithmetic grammar. No command, variable or function evaluation.
pub fn calculate(input: &str) -> Option<String> {
    if input.len() > 128 || !input.contains(['+', '-', '*', '/']) {
        return None;
    }
    let mut rest = input;
    let value = expression(&mut rest, 0)?;
    (rest.trim().is_empty() && value.is_finite()).then(|| value.to_string())
}

fn expression(rest: &mut &str, min_priority: u8) -> Option<f64> {
    *rest = rest.trim_start();
    let mut value = if let Some(tail) = rest.strip_prefix('(') {
        *rest = tail;
        let number = expression(rest, 0)?;
        *rest = rest.trim_start().strip_prefix(')')?;
        number
    } else if let Some(tail) = rest.strip_prefix('-') {
        *rest = tail;
        -expression(rest, 3)?
    } else {
        let n = rest
            .bytes()
            .take_while(|c| c.is_ascii_digit() || *c == b'.')
            .count();
        let number = rest[..n].parse().ok()?;
        *rest = &rest[n..];
        number
    };
    loop {
        *rest = rest.trim_start();
        let Some(op) = rest.as_bytes().first().copied() else {
            break;
        };
        let priority = match op {
            b'+' | b'-' => 1,
            b'*' | b'/' => 2,
            _ => break,
        };
        if priority < min_priority {
            break;
        }
        *rest = &rest[1..];
        let right = expression(rest, priority + 1)?;
        value = match op {
            b'+' => value + right,
            b'-' => value - right,
            b'*' => value * right,
            _ => value / right,
        };
        if !value.is_finite() {
            return None;
        }
    }
    Some(value)
}

#[test]
fn handles_precedence_and_rejects_non_arithmetic() {
    assert_eq!(calculate("2 + 3 * (4 - 1)"), Some("11".into()));
    assert_eq!(calculate("-3 / 2"), Some("-1.5".into()));
    for text in ["1 / 0", "rm -rf /", "1 +", "(1+2", "1;echo", "2 4+2"] {
        assert_eq!(calculate(text), None);
    }
}
