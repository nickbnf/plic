use std::collections::VecDeque;

use super::EvalError;
use super::PlicType;

pub fn plus(mut operands: VecDeque<PlicType>) -> Result<PlicType, EvalError> {
    let mut s = 0;
    while let Some(PlicType::Integer(n)) = operands.pop_front() {
        s = s + n;
    }
    Ok(PlicType::Integer(s))
}

pub fn minus(mut operands: VecDeque<PlicType>) -> Result<PlicType, EvalError> {
    let mut s = 0;
    if let Some(PlicType::Integer(n)) = operands.pop_front() {
        s = n;
        while let Some(PlicType::Integer(n)) = operands.pop_front() {
            s = s - n;
        }
    }
    Ok(PlicType::Integer(s))
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use crate::eval::PlicType;

    #[test]
    fn plus_2_operands() {
        let operands = VecDeque::from([PlicType::Integer(1), PlicType::Integer(5)]);

        assert!(matches!(
            super::plus(operands),
            Ok(super::PlicType::Integer(6))
        ));
    }

    #[test]
    fn minus_2_operands() {
        let operands = VecDeque::from([PlicType::Integer(5), PlicType::Integer(1)]);

        assert!(matches!(
            super::minus(operands),
            Ok(super::PlicType::Integer(4))
        ));
    }
}
