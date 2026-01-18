use pest::iterators::Pairs;

use crate::{structs::*, Rule};

#[derive(Debug)]
pub struct Ast<'a> {
    expr: Vec<Box<Expr<'a>>>
}

impl <'a> Ast<'a> {
    pub fn build(mut pairs: Pairs<'a, Rule>) -> Self {
        Self { expr: Expr::build(pairs.next().unwrap().into_inner()) }
    }
}
