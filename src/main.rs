use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::execution_engine::{ExecutionEngine, JitFunction};
use inkwell::module::Module;
use inkwell::OptimizationLevel;

use pest::{iterators::Pairs, Parser};
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct PortugolParser;

mod structs;
mod parser;

fn main() {
    let source = std::fs::read_to_string("main.pt").unwrap();
    let mut pairs = PortugolParser::parse(Rule::program, &source).unwrap();
    let pairs = pairs.next().unwrap().into_inner();
    let ast = parser::Ast::build(pairs);
    println!("{:?}", ast);
}
