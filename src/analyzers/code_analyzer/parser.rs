use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "gml.pest"]
struct GmlParserPriv;

pub struct ParseError {
    message: String,
    location: (u32, u32),
}

pub struct GmlAst {}

pub fn parse(input: &str) -> Result<GmlAst, ParseError> {
    match GmlParserPriv::parse(Rule::main, input) {
        Err(e) => Err(ParseError {
            message: "".into(),
            location: (1, 1),
        }),
        Ok(_) => Ok(GmlAst {}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_parses(input: &str) {
        match parse(input) {
            Ok(_) => {}
            Err(_e) => panic!("TODO: proper error message"),
        }
    }

    #[test]
    fn test_empty() {
        assert_parses("");
    }
}
