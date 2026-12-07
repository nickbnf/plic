/// Implements our evaluator!
mod builtins;

use crate::lexer;

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::iter::Peekable;

type HeapIndex = usize;

/// A plic expression
#[derive(Clone, Debug)]
pub enum PlicType {
    /// Integer (atom)
    Integer(usize),
    /// Primitive (built-in) operation (atom)
    Operation {
        function: fn(operands: VecDeque<PlicType>) -> Result<PlicType, EvalError>,
    },
    /// A symbol (atom)
    Symbol(String),
    /// A pair, maybe used as the head of a list
    Pair(Box<PlicType>, Box<PlicType>),
    Lambda {
        bound_var: String,
        expression: String,
    },
    Keyword,
    /// An end of list
    Nil,
}

impl fmt::Display for PlicType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            &PlicType::Integer(n) => write!(f, "{}", n),
            &PlicType::Operation { function: _ } => write!(f, "Built-in operation"),
            &PlicType::Symbol(ref s) => write!(f, "'{}", s),
            &PlicType::Lambda {
                ref bound_var,
                ref expression,
            } => write!(f, "{} => {}", bound_var, expression),
            _ => write!(f, "Unknown"),
        }
    }
}

/// An error returned by the evaluator
#[derive(Debug)]
pub enum EvalError {
    /// The evaluator has encountered a closing parenthesis, not an error per se.
    Close,
    /// The operation in a combination cannot be applied.
    NonApplicable,
    /// Non-expected token
    Unexpected,
    /// Other error.
    Other,
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            &EvalError::NonApplicable => write!(f, "Operation not applicable"),
            &EvalError::Unexpected => write!(f, "Unexpected token"),
            &EvalError::Other => write!(f, "Error"),
            _ => write!(f, "Unknown"),
        }
    }
}

impl std::error::Error for EvalError {}

/// An environment, a list of binding to their values
///
/// Environments are stacked with the head of the list being the insidemost frame.
/// The outsidemost is the global environment.
struct Environment {
    bindings: HashMap<String, PlicType>,
}

impl Environment {
    fn new() -> Environment {
        Environment {
            bindings: HashMap::new(),
        }
    }
}

/// Parse and evaluate the passed string
pub fn evaluate_line(line: String) -> Result<String, String> {
    let mut global_env = Environment::new();
    let mut tokens = lexer::tokens(&line).peekable();
    match evaluate_expression(&mut tokens, &mut global_env) {
        Ok(r) => Ok(format!("{}", r)),
        Err(e) => Err(format!("{}", e)),
    }
}

fn apply(operation: PlicType, operands: VecDeque<PlicType>) -> Result<PlicType, EvalError> {
    match operation {
        PlicType::Operation { function } => function(operands),
        _ => Err(EvalError::NonApplicable),
    }
}

/// Parse and rewrite an expression
fn copy_expression<T>(tokens: &mut T, copy: String) -> Result<String, EvalError>
where
    T: Iterator<Item = lexer::Token>,
{
    if let Some(token) = tokens.next() {
        match token {
            lexer::Token::Number(n) => Ok(copy + &n.to_string() + " "),
            lexer::Token::Plus => Ok(copy + &"+ "),
            lexer::Token::Minus => Ok(copy + &"- "),
            lexer::Token::Lambda => Ok(copy + &"λ "),
            lexer::Token::Word(w) => Ok(copy + &w + " "),
            lexer::Token::ParenOpen => {
                let mut string = copy + &"( ".to_string();
                while let Ok(new_string) = copy_expression(tokens, string.clone()) {
                    string = new_string;
                }
                // TODO: add error if finishes with anything else than Close
                string = string + ") ";
                println!("{}", &string);
                Ok(string)
            }
            lexer::Token::ParenClose => Err(EvalError::Close),
            _ => Err(EvalError::Other),
        }
    } else {
        Err(EvalError::Other)
    }
}

/// Parse a list as a tree of pairs, no evaluation
/// Opening '(' must be removed before calling
fn read_list<T>(tokens: &mut Peekable<T>) -> Result<PlicType, EvalError>
where
    T: Iterator<Item = lexer::Token>,
{
    // _ = tokens.next();
    let car = if let Some(token) = tokens.next() {
        println!("read_list - Token: {:?}", token);
        match token {
            lexer::Token::ParenClose => PlicType::Nil,
            lexer::Token::Number(n) => PlicType::Integer(n),
            lexer::Token::Word(w) => PlicType::Symbol(w),
            lexer::Token::ParenOpen => {
                if let Ok(cdr) = read_list(tokens) {
                    cdr
                } else {
                    return Err(EvalError::Other);
                }
            }
            _ => return Err(EvalError::Other),
        }
    } else {
        return Err(EvalError::Other);
    };

    println!("read_list - car: {:?}", car);
    match car {
        PlicType::Nil => {
            return Ok(PlicType::Pair(
                Box::new(PlicType::Nil),
                Box::new(PlicType::Nil),
            ));
        }
        _ => {
            if let Some(token) = tokens.peek() {
                println!("read_list - Token: {:?}", token);
                let cdr = match token {
                    lexer::Token::ParenClose => {
                        _ = tokens.next();
                        PlicType::Nil
                    }
                    _ => {
                        if let Ok(cdr) = read_list(tokens) {
                            cdr
                        } else {
                            return Err(EvalError::Other);
                        }
                    }
                };
                println!("read_list - cdr: {:?}", car);
                return Ok(PlicType::Pair(Box::new(car), Box::new(cdr)));
            } else {
                return Err(EvalError::Other);
            };
        }
    }
}

/// Read a stream of tokens and evaluate the expression
fn evaluate_expression<T>(
    tokens: &mut Peekable<T>,
    env: &mut Environment,
) -> Result<PlicType, EvalError>
where
    T: Iterator<Item = lexer::Token>,
{
    if let Some(token) = tokens.next() {
        println!("Token: {:?}", token);
        match token {
            lexer::Token::Number(n) => Ok(PlicType::Integer(n)),
            lexer::Token::Plus => Ok(PlicType::Operation {
                function: builtins::plus,
            }),
            lexer::Token::Minus => Ok(PlicType::Operation {
                function: builtins::minus,
            }),
            lexer::Token::Word(w) => match w {
                _ => match env.bindings.get(&w) {
                    Some(ref value) => {
                        let copy = (*value).clone();
                        Ok(copy)
                    }
                    None => Ok(PlicType::Symbol(w)),
                },
            },
            lexer::Token::ParenOpen => {
                // A sub-expression
                // First check the first token for special form
                if let Some(first_token) = tokens.peek() {
                    match first_token {
                        lexer::Token::Lambda => {
                            println!(" ParenOpen: lambda");
                            _ = tokens.next();
                            if let Some(lexer::Token::ParenOpen) = tokens.next() {
                                if let Ok(list) = read_list(tokens) {
                                    println!("List: {:?}", list);
                                }
                            }
                            Err(EvalError::Other)
                        }
                        lexer::Token::ParenClose => Err(EvalError::Other),
                        _ => {
                            // It is a normal function application
                            if let Ok(operation) = evaluate_expression(tokens, env) {
                                if let PlicType::Keyword = operation {
                                    // lambda is a special form
                                    if let Ok(PlicType::Symbol(bound_sym)) =
                                        evaluate_expression(tokens, env)
                                    {
                                        if let Ok(s) = copy_expression(tokens, "".to_string()) {
                                            Ok(PlicType::Lambda {
                                                bound_var: bound_sym,
                                                expression: s,
                                            })
                                        } else {
                                            Err(EvalError::Other)
                                        }
                                    } else {
                                        Err(EvalError::Other)
                                    }
                                } else {
                                    // Applicative evaluation
                                    let mut operands: VecDeque<PlicType> = VecDeque::new();
                                    loop {
                                        match evaluate_expression(tokens, env) {
                                            Ok(operand) => operands.push_back(operand),
                                            Err(err) => match err {
                                                EvalError::Close => break,
                                                _ => return Err(EvalError::Unexpected),
                                            },
                                        }
                                    }
                                    // TODO: add error if finishes with anything else than Close

                                    apply(operation, operands)
                                }
                            } else {
                                Err(EvalError::Other)
                            }
                        }
                    }
                } else {
                    Err(EvalError::Other) // Nothing after parenthese
                }
            }
            lexer::Token::ParenClose => Err(EvalError::Close),
            _ => Err(EvalError::Other),
        }
    } else {
        Err(EvalError::Other)
    }
}

#[cfg(test)]
mod tests {
    use crate::lexer;

    #[test]
    fn one_builtin() {
        let mut env = super::Environment::new();
        let tokens = vec![
            lexer::Token::ParenOpen,
            lexer::Token::Plus,
            lexer::Token::Number(1),
            lexer::Token::Number(2),
            lexer::Token::ParenClose,
        ];

        assert!(matches!(
            super::evaluate_expression(&mut tokens.into_iter().peekable(), &mut env),
            Ok(super::PlicType::Integer(3))
        ));
    }

    #[test]
    fn nested_builtins() {
        let mut env = super::Environment::new();
        let tokens = vec![
            lexer::Token::ParenOpen,
            lexer::Token::Plus,
            lexer::Token::ParenOpen,
            lexer::Token::Plus,
            lexer::Token::ParenOpen,
            lexer::Token::Plus,
            lexer::Token::Number(1),
            lexer::Token::Number(2),
            lexer::Token::ParenClose,
            lexer::Token::ParenClose,
            lexer::Token::ParenOpen,
            lexer::Token::Plus,
            lexer::Token::Number(10),
            lexer::Token::Number(20),
            lexer::Token::ParenClose,
            lexer::Token::ParenClose,
        ];

        assert!(matches!(
            super::evaluate_expression(&mut tokens.into_iter().peekable(), &mut env),
            Ok(super::PlicType::Integer(33))
        ));
    }

    #[test]
    fn lambda_identity() {
        let mut env = super::Environment::new();
        let tokens = vec![
            lexer::Token::ParenOpen,
            lexer::Token::Lambda,
            lexer::Token::Word("x".to_string()),
            lexer::Token::Word("x".to_string()),
            lexer::Token::ParenClose,
        ];

        match super::evaluate_expression(&mut tokens.into_iter().peekable(), &mut env) {
            Ok(super::PlicType::Lambda {
                bound_var: ref b,
                expression: ref e,
            }) => {
                assert_eq!(b, "x");
                assert_eq!(e, "x ");
            }
            _ => assert!(false),
        }
    }

    #[test]
    fn error_non_applicable() {
        let mut env = super::Environment::new();
        let tokens = vec![
            lexer::Token::ParenOpen,
            lexer::Token::Number(1),
            lexer::Token::Number(2),
            lexer::Token::Number(3),
            lexer::Token::ParenClose,
        ];

        assert!(matches!(
            super::evaluate_expression(&mut tokens.into_iter().peekable(), &mut env),
            Err(super::EvalError::NonApplicable)
        ));
    }

    #[test]
    fn copy() {
        let tokens = vec![
            lexer::Token::ParenOpen,
            lexer::Token::Number(1),
            lexer::Token::Number(2),
            lexer::Token::Number(3),
            lexer::Token::ParenClose,
        ];

        assert_eq!(
            match super::copy_expression(&mut tokens.into_iter(), "".to_string()) {
                Ok(string) => string,
                _ => panic!(),
            },
            "( 1 2 3 ) ".to_string()
        );
    }

    #[test]
    fn copy2() {
        let tokens = vec![
            lexer::Token::ParenOpen,
            lexer::Token::Number(1),
            lexer::Token::ParenOpen,
            lexer::Token::Number(2),
            lexer::Token::Number(3),
            lexer::Token::ParenClose,
            lexer::Token::Number(3),
            lexer::Token::ParenClose,
        ];

        assert_eq!(
            match super::copy_expression(&mut tokens.into_iter(), "".to_string()) {
                Ok(string) => string,
                _ => panic!(),
            },
            "( 1 ( 2 3 ) 3 ) ".to_string()
        );
    }

    #[test]
    fn copy3() {
        let tokens = vec![
            lexer::Token::ParenOpen,
            lexer::Token::Number(1),
            lexer::Token::ParenOpen,
            lexer::Token::Number(2),
            lexer::Token::ParenOpen,
            lexer::Token::Lambda,
            lexer::Token::Word("abc".to_string()),
            lexer::Token::Plus,
            lexer::Token::Minus,
            lexer::Token::ParenClose,
            lexer::Token::ParenClose,
            lexer::Token::Number(3),
            lexer::Token::ParenClose,
        ];

        assert_eq!(
            match super::copy_expression(&mut tokens.into_iter(), "".to_string()) {
                Ok(string) => string,
                _ => panic!(),
            },
            "( 1 ( 2 ( λ abc + - ) ) 3 ) ".to_string()
        );
    }
}
