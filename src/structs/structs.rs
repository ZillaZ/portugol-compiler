use pest::iterators::{Pair, Pairs};

use crate::Rule;

#[derive(Clone, Debug, Default)]
pub enum Datatype {
    Integer,
    Real,
    Boolean,
    Char,
    Text,
    Array(Box<Type>, usize),
    #[default]
    Void
}

#[derive(Clone, Debug, Default)]
pub struct Type {
    datatype: Datatype,
    is_ref: bool
}

impl Type {
    pub fn build(pairs: Pairs<Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::reference => ret.is_ref = true,
                Rule::real_datatype => ret.datatype = Datatype::Real,
                Rule::integer_datatype => ret.datatype = Datatype::Integer,
                Rule::void_datatype => ret.datatype = Datatype::Void,
                Rule::bool_datatype => ret.datatype = Datatype::Boolean,
                Rule::char_datatype => ret.datatype = Datatype::Char,
                Rule::text_datatype => ret.datatype = Datatype::Text,
                Rule::array_type => ret = ret.make_array(pair.into_inner()),
                rule => unreachable!("Found unreachable rule while building Type: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }

    pub fn make_array(&self, pairs: Pairs<Rule>) -> Self {
        let mut ret = self.clone();
        for pair in pairs {
            let size = extract_str(pair).parse().unwrap();
            ret.datatype = Datatype::Array(Box::new(ret.clone()), size);
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct Parameter<'a> {
    name: &'a str,
    datatype: Type
}

impl <'a> Parameter<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::name => ret.name = extract_str(pair),
                Rule::datatype => ret.datatype = Type::build(pair.into_inner()),
                rule => unreachable!("Found unreachable rule while building Parameter: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct Function<'a> {
    name: &'a str,
    datatype: Option<Type>,
    parameters: Vec<Parameter<'a>>,
    body: Vec<Box<Expr<'a>>>
}

impl <'a> Function<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::name => ret.name = extract_str(pair),
                Rule::datatype => ret.datatype = Some(Type::build(pair.into_inner())),
                Rule::parameter => ret.parameters.push(Parameter::build(pair.into_inner())),
                Rule::expr => ret.body = Expr::build(pair.into_inner()),
                rule => unreachable!("Found unreachable rule while building Function: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct Import<'a> {
    original_name: &'a str,
    new_name: &'a str
}

impl <'a> Import<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::name => if ret.original_name.is_empty() {
                    ret.original_name = extract_str(pair);
                }else{
                    ret.new_name = extract_str(pair);
                },
                rule => unreachable!("Found unreachable rule while building Import: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

fn extract_str<'a>(pair: Pair<'a, Rule>) -> &'a str {
    pair.as_str().trim()
}

#[derive(Debug, Default)]
pub enum Value<'a> {
    Integer(i64),
    Real(f64),
    Char(char),
    Text(&'a str),
    Bool(bool),
    Variable(&'a str),
    BinaryOperation(BinaryOperation<'a>),
    UnaryOperation(UnaryOperation<'a>),
    FunctionCall(FunctionCall<'a>),
    #[default]
    Void
}

impl <'a> Value<'a> {
    fn build(mut pairs: Pairs<'a, Rule>) -> Self {
        let pair = pairs.next().unwrap();
        match pair.as_rule() {
            Rule::integer => Self::Integer(extract_str(pair).parse().unwrap()),
            Rule::real => Self::Real(extract_str(pair).parse().unwrap()),
            Rule::char => Self::Char(extract_str(pair).chars().next().unwrap()),
            Rule::text => Self::Text(extract_str(pair)),
            Rule::bool => Self::Bool(extract_str(pair) == "verdadeiro"),
            Rule::name => Self::Variable(extract_str(pair)),
            Rule::binary_operation => Self::BinaryOperation(BinaryOperation::build(pair.into_inner())),
            Rule::unary_operation => Self::UnaryOperation(UnaryOperation::build(pair.into_inner())),
            Rule::function_call => Self::FunctionCall(FunctionCall::build(pair.into_inner())),
            rule => unreachable!("Found unreachable rule while building Value: {:?} {rule:?}", pair.line_col())
        }
    }
}

#[derive(Debug, Default)]
pub struct Declaration<'a> {
    name: &'a str,
    datatype: Type,
    value: Option<Value<'a>>,
    is_const: bool
}

impl <'a> Declaration<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::name => ret.name = extract_str(pair),
                Rule::datatype => ret.datatype = Type::build(pair.into_inner()),
                Rule::value => ret.value = Some(Value::build(pair.into_inner())),
                Rule::array_type => ret.datatype = ret.datatype.make_array(pair.into_inner()),
                Rule::variable_modifier => ret.is_const = true,
                rule => unreachable!("Unreachable rule found while building Declaration: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct Assignment<'a> {
    target: &'a str,
    index: Vec<usize>,
    value: Value<'a>
}

impl <'a> Assignment<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::name => ret.target = extract_str(pair),
                Rule::value => ret.value = Value::build(pair.into_inner()),
                Rule::array_type => ret.index = pair.into_inner().map(|p| extract_str(p).parse().unwrap()).collect(),
                rule => unreachable!("Found unreachable rule while building Assignment: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub enum OverloadedOperator {
    #[default]
    Add,
    Sub
}

impl OverloadedOperator {
    pub fn build(mut pairs: Pairs<Rule>) -> Self {
        let pair = pairs.next().unwrap();
        match pair.as_rule() {
            Rule::add => Self::Add,
            Rule::sub => Self::Sub,
            rule => unreachable!("Found unreachable rule while building OverloadedOperator: {:?} {rule:?}", pair.line_col())
        }
    }
}

#[derive(Debug, Default)]
pub struct OverloadedOperation<'a> {
    target: Value<'a>,
    operation: OverloadedOperator,
    is_prefix: bool
}

impl <'a> OverloadedOperation<'a> {
    pub fn build(mut pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        let pair = pairs.next().unwrap();
        ret.is_prefix = pair.as_rule() == Rule::prefix_overloaded_operation;
        let pairs = pair.into_inner();
        for pair in pairs {
            match pair.as_rule() {
                Rule::value => ret.target = Value::build(pair.into_inner()),
                Rule::overloaded_operator => ret.operation = OverloadedOperator::build(pair.into_inner()),
                rule => unreachable!("Found unreachable rule while building OverloadedOperation: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub enum Otherwise<'a> {
    Else(Else<'a>),
    ElseIf(ElseIf<'a>),
    #[default]
    Void
}

impl <'a> Otherwise<'a> {
    pub fn build(pair: Pair<'a, Rule>) -> Self {
        match pair.as_rule() {
            Rule::r#else => Self::Else(Else::build(pair.into_inner())),
            Rule::else_if => Self::ElseIf(ElseIf::build(pair.into_inner())),
            rule => unreachable!("Found unreachable rule while building Otherwise: {:?} {rule:?}", pair.line_col())
        }
    }
}

#[derive(Debug, Default)]
pub struct Else<'a> {
    body: Vec<Box<Expr<'a>>>
}

impl <'a> Else<'a> {
    pub fn build(mut pairs: Pairs<'a, Rule>) -> Self {
        Self { body: Expr::build(pairs.next().unwrap().into_inner()) }
    }
}

#[derive(Debug, Default)]
pub struct ElseIf<'a> {
    condition: Value<'a>,
    body: Vec<Box<Expr<'a>>>,
    otherwise: Option<Box<Otherwise<'a>>>
}

impl <'a> ElseIf<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::value => ret.condition = Value::build(pair.into_inner()),
                Rule::expr => ret.body = Expr::build(pair.into_inner()),
                Rule::r#else | Rule::else_if => ret.otherwise = Some(Box::new(Otherwise::build(pair))),
                rule => unreachable!("Found unreachable rule while building ElseIf: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct If<'a> {
    condition: Value<'a>,
    body: Vec<Box<Expr<'a>>>,
    otherwise: Option<Otherwise<'a>>
}

impl <'a> If<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::value => ret.condition = Value::build(pair.into_inner()),
                Rule::expr => ret.body = Expr::build(pair.into_inner()),
                Rule::r#else | Rule::else_if => ret.otherwise = Some(Otherwise::build(pair)),
                rule => unreachable!("Found unreachable rule while building If: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct SwitchCase<'a> {
    target: Value<'a>,
    cases: Vec<Case<'a>>,
    default: Vec<Box<Expr<'a>>>
}

impl<'a> SwitchCase<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::value => ret.target = Value::build(pair.into_inner()),
                Rule::case => ret.cases.push(Case::build(pair.into_inner())),
                Rule::default_case => ret.default = Expr::build(pair.into_inner().next().unwrap().into_inner()),
                rule => unreachable!("Found unreachable rule while building SwitchCase: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct Case<'a> {
    value: Value<'a>,
    body: Vec<Box<Expr<'a>>>
}

impl <'a> Case<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::value => ret.value = Value::build(pair.into_inner()),
                Rule::expr => ret.body = Expr::build(pair.into_inner()),
                rule => unreachable!("Found unreachable rule while building Case: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct WhileLoop<'a> {
    condition: Value<'a>,
    body: Vec<Box<Expr<'a>>>
}

impl <'a> WhileLoop<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::value => ret.condition = Value::build(pair.into_inner()),
                Rule::expr => ret.body = Expr::build(pair.into_inner()),
                rule => unreachable!("Found unreachable rule while building WhileLoop: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct ForLoop<'a> {
    target: Option<Value<'a>>,
    condition: Option<Value<'a>>,
    execute: Option<Box<Expr<'a>>>,
    body: Vec<Box<Expr<'a>>>
}

impl <'a> ForLoop<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        let mut first_value_pass = false;
        for pair in pairs {
            match pair.as_rule() {
                Rule::value => if !first_value_pass {
                    first_value_pass = true;
                    ret.target = Some(Value::build(pair.into_inner()));
                }else{
                    ret.condition = Some(Value::build(pair.into_inner()));
                },
                Rule::expr => ret.body = Expr::build(pair.into_inner()),
                _ => ret.execute = Expr::build(Pairs::single(pair)).pop()
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct DoWhile<'a> {
    condition: Value<'a>,
    body: Vec<Box<Expr<'a>>>
}

impl <'a> DoWhile<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::value => ret.condition = Value::build(pair.into_inner()),
                Rule::expr => ret.body = Expr::build(pair.into_inner()),
                rule => unreachable!("Found unreachable rule while building DoWhile: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct Return<'a> {
    value: Option<Value<'a>>
}

impl <'a> Return<'a> {
    pub fn build(mut pairs: Pairs<'a, Rule>) -> Self {
        let Some(pair) = pairs.next() else {
            return Self { value: None }
        };
        match pair.as_rule() {
            Rule::value => Self { value: Some(Value::build(pair.into_inner())) },
            rule => unreachable!("Found unreachable rule while building Return: {:?} {rule:?}", pair.line_col())
        }
    }
}

#[derive(Debug, Default)]
pub struct FunctionCall<'a> {
    names: Vec<&'a str>,
    arguments: Vec<Value<'a>>
}

impl <'a> FunctionCall<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::name => ret.names.push(extract_str(pair)),
                Rule::value => ret.arguments.push(Value::build(pair.into_inner())),
                rule => unreachable!("Found unreachable rule while building FunctionCall: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug, PartialEq)]
pub enum MathOperator {
    Add,
    Sub,
    Mul,
    Div,
    IntegerDiv,
    Mod
}

impl MathOperator {
    pub fn build(mut pairs: Pairs<Rule>) -> Self {
        let pair = pairs.next().unwrap();
        match pair.as_rule() {
            Rule::plus => Self::Add,
            Rule::minus => Self::Sub,
            Rule::mul => Self::Mul,
            Rule::real_div => Self::Div,
            Rule::integer_div => Self::IntegerDiv,
            Rule::r#mod => Self::Mod,
            rule => unreachable!("Found unreachable rule while building MathOperator: {:?} {rule:?}", pair.line_col())
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum BooleanOperator {
    Eq,
    Neq,
    Lt,
    Gt,
    Lte,
    Gte,
    Or,
    Xor,
    And
}

impl BooleanOperator {
    pub fn build(mut pairs: Pairs<Rule>) -> Self {
        let pair = pairs.next().unwrap();
        match pair.as_rule() {
            Rule::eq => Self::Eq,
            Rule::neq => Self::Neq,
            Rule::lt => Self::Lt,
            Rule::gt => Self::Gt,
            Rule::lte => Self::Lte,
            Rule::gte => Self::Gte,
            Rule::or => Self::Or,
            Rule::xor => Self::Xor,
            Rule::and => Self::And,
            rule => unreachable!("Found unreachable rule while building BooleanOperator: {:?} {rule:?}", pair.line_col())
        }
    }
}

#[derive(Debug, Default, PartialEq)]
pub enum BinaryOperator {
    MathOperator(MathOperator),
    BooleanOperator(BooleanOperator),
    #[default]
    Void
}

impl BinaryOperator {
    pub fn build(pair: Pair<Rule>) -> Self {
        match pair.as_rule() {
            Rule::binary_operator => Self::MathOperator(MathOperator::build(pair.into_inner())),
            Rule::boolean_operator => Self::BooleanOperator(BooleanOperator::build(pair.into_inner())),
            rule => unreachable!("Found unreachable rule while building BinaryOperator: {:?} {rule:?}", pair.line_col())
        }
    }
}

#[derive(Debug, Default)]
pub struct BinaryOperation<'a> {
    left: Box<Value<'a>>,
    op: BinaryOperator,
    right: Box<Value<'a>>
}

impl <'a> BinaryOperation<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::value => if ret.op == BinaryOperator::Void {
                    ret.left = Box::new(Value::build(pair.into_inner()));
                }else{
                    ret.right = Box::new(Value::build(pair.into_inner()));
                },
                Rule::binary_operator | Rule::boolean_operator => ret.op = BinaryOperator::build(pair),
                _ => if ret.op == BinaryOperator::Void {
                    ret.left = Box::new(Value::build(Pairs::single(pair)));
                }else{
                    ret.right = Box::new(Value::build(Pairs::single(pair)));
                }
            }
        }
        ret
    }
}

#[derive(Debug, Default)]
pub struct UnaryOperation<'a> {
    op: BinaryOperator,
    value: Box<Value<'a>>
}

impl <'a> UnaryOperation<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Self {
        let mut ret = Self::default();
        for pair in pairs {
            match pair.as_rule() {
                Rule::binary_operator | Rule::boolean_operator => ret.op = BinaryOperator::build(pair),
                Rule::value => ret.value = Box::new(Value::build(pair.into_inner())),
                rule => unreachable!("Found unreachable rule while building UnaryOperation: {:?} {rule:?}", pair.line_col())
            }
        }
        ret
    }
}

#[derive(Debug)]
pub enum Expr<'a> {
    Function(Function<'a>),
    Import(Import<'a>),
    Declaration(Declaration<'a>),
    Assignment(Assignment<'a>),
    OverloadedOperation(OverloadedOperation<'a>),
    If(If<'a>),
    SwitchCase(SwitchCase<'a>),
    WhileLoop(WhileLoop<'a>),
    ForLoop(ForLoop<'a>),
    DoWhile(DoWhile<'a>),
    Return(Return<'a>),
    FunctionCall(FunctionCall<'a>),
    Comment(&'a str),
    Break
}

impl <'a> Expr<'a> {
    pub fn build(pairs: Pairs<'a, Rule>) -> Vec<Box<Self>> {
        pairs.map(|pair| Box::new(match pair.as_rule() {
            Rule::function => Function::build(pair.into_inner()).into(),
            Rule::import => Import::build(pair.into_inner()).into(),
            Rule::variable_declaration => Declaration::build(pair.into_inner()).into(),
            Rule::assignment => Assignment::build(pair.into_inner()).into(),
            Rule::overloaded_operation => OverloadedOperation::build(pair.into_inner()).into(),
            Rule::r#if => If::build(pair.into_inner()).into(),
            Rule::switch_case => SwitchCase::build(pair.into_inner()).into(),
            Rule::for_loop => ForLoop::build(pair.into_inner()).into(),
            Rule::do_while => DoWhile::build(pair.into_inner()).into(),
            Rule::while_loop => WhileLoop::build(pair.into_inner()).into(),
            Rule::r#return => Return::build(pair.into_inner()).into(),
            Rule::function_call => FunctionCall::build(pair.into_inner()).into(),
            Rule::comment => Expr::Comment(extract_str(pair)),
            Rule::r#break => Expr::Break,
            rule => unreachable!("Found unreachable rule while building Expr: {:?} {rule:?}", pair.line_col())
        })
        ).collect()
    }
}

impl <'a> From<Function<'a>> for Expr<'a> {
    fn from(value: Function<'a>) -> Self {
        Self::Function(value)
    }
}

impl<'a> From<Import<'a>> for Expr<'a> {
    fn from(value: Import<'a>) -> Self {
        Self::Import(value)
    }
}

impl<'a> From<Declaration<'a>> for Expr<'a> {
    fn from(value: Declaration<'a>) -> Self {
        Self::Declaration(value)
    }
}

impl<'a> From<Assignment<'a>> for Expr<'a> {
    fn from(value: Assignment<'a>) -> Self {
        Self::Assignment(value)
    }
}

impl<'a> From<OverloadedOperation<'a>> for Expr<'a> {
    fn from(value: OverloadedOperation<'a>) -> Self {
        Self::OverloadedOperation(value)
    }
}

impl<'a> From<If<'a>> for Expr<'a> {
    fn from(value: If<'a>) -> Self {
        Self::If(value)
    }
}

impl<'a> From<SwitchCase<'a>> for Expr<'a> {
    fn from(value: SwitchCase<'a>) -> Self {
        Self::SwitchCase(value)
    }
}

impl<'a> From<WhileLoop<'a>> for Expr<'a> {
    fn from(value: WhileLoop<'a>) -> Self {
        Self::WhileLoop(value)
    }
}

impl<'a> From<ForLoop<'a>> for Expr<'a> {
    fn from(value: ForLoop<'a>) -> Self {
        Self::ForLoop(value)
    }
}

impl<'a> From<DoWhile<'a>> for Expr<'a> {
    fn from(value: DoWhile<'a>) -> Self {
        Self::DoWhile(value)
    }
}

impl<'a> From<Return<'a>> for Expr<'a> {
    fn from(value: Return<'a>) -> Self {
        Self::Return(value)
    }
}

impl<'a> From<FunctionCall<'a>> for Expr<'a> {
    fn from(value: FunctionCall<'a>) -> Self {
        Self::FunctionCall(value)
    }
}
