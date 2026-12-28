use pest::{
    Parser,
    error::{ErrorVariant, LineColLocation},
};
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "gml.pest"]
struct GmlParserPriv;

#[derive(Clone, Debug)]
pub struct ParseError {
    message: String,
    location: LineColLocation,
}

pub struct GmlAst {}

fn make_parse_error<R>(e: pest::error::Error<R>) -> ParseError
where
    R: std::fmt::Debug,
{
    match e.variant {
        ErrorVariant::ParsingError {
            positives: _,
            negatives: _,
        } => (),
        ErrorVariant::CustomError { message: _ } => todo!("TODO"),
    }

    eprintln!("{e:?}");
    ParseError {
        message: "".into(),
        location: e.line_col,
    }
}

pub fn parse(input: &str) -> Result<GmlAst, ParseError> {
    let _ = GmlParserPriv::parse(Rule::main, input).map_err(make_parse_error)?;
    Ok(GmlAst {})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show_code(text: &str) {
        eprintln!("Code:");
        for line in text.split("\n") {
            eprintln!("  {}", line.trim_end());
        }
    }

    /// Assert that a rule parses
    fn apr(rule: Rule, input: &str) {
        if let Err(e) = GmlParserPriv::parse(rule, input) {
            let e = make_parse_error(e);
            show_code(input);
            eprintln!("Failed to parse: {}", e.message);
            eprintln!("  Location: {:?}", e.location);
            panic!();
        }
    }

    /// Assert that the main rule parses
    fn ap(input: &str) {
        if let Err(e) = parse(input) {
            show_code(input);
            eprintln!("Failed to parse: {}", e.message);
            eprintln!("  Location: {:?}", e.location);
            panic!();
        }
    }

    #[test]
    fn test_empty() {
        ap("");
        ap(" ");
        ap(" \n\t");
    }

    #[test]
    fn test_literals() {
        apr(Rule::ident, "hello");
        apr(Rule::ident, "hWow");
        apr(Rule::ident, "h192306");

        apr(Rule::number, "1200");
        apr(Rule::number, "+500");
        apr(Rule::number, "-120");

        apr(Rule::string, r#""foo""#);
        apr(Rule::string, r#""bar\nbaz""#);
        apr(Rule::string, r#""bar\"abc""#);
    }

    #[test]
    fn test_decl() {
        // one decl
        ap("x = 10");
        ap("x = 10;");

        // two decls
        ap("x = 10; y = 20");
        ap("x = 10\ny = \"hello\"");
        ap("x = 10 y = 20"); // TODO: does this parse in GML?
    }

    #[test]
    fn test_comment() {
        ap("x = 10; // foo");
        ap("x = /* bar */ 10;");
    }
}
