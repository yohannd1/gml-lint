use pest::{
    Parser,
    error::{ErrorVariant, LineColLocation},
};
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "src/analyzers/code_analyzer/gml.pest"]
struct GmlParserPriv;

#[derive(Clone, Debug)]
pub struct ParseError {
    message: String,
    location: LineColLocation,
}

pub struct GmlAst {}

// TODO: OH GOD!! MACROS!!!!!!!!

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
        apr(Rule::ident, "_inst");
        apr(Rule::ident, "foo_bar");
        apr(Rule::ident, "bazz");

        apr(Rule::number, "1200");
        apr(Rule::number, "+500");
        apr(Rule::number, "-120");

        apr(Rule::string, r#""foo""#);
        apr(Rule::string, r#""bar\nbaz""#);
        apr(Rule::string, r#""bar\"abc""#);
    }

    #[test]
    fn test_decl_ass() {
        ap("var i = 0;");
        ap("var msg = \"hello\";");

        ap("x = 10");
        ap("x = 10;");

        ap("x = 10; y = 20");
        ap("x = 10\ny = \"hello\"");
        ap("x = 10 y = 20"); // yes, this does parse in GML.

        ap("x++");
        ap("x--");
        ap("--x");
        ap("++x");
    }

    #[test]
    fn test_lvalue() {
        ap("x.y++");
        ap("foo.bar.baz++");
        ap("foo[10] += 5;");
        ap("foo[$ \"hello\"] += 5;");
    }

    #[test]
    fn test_expr_infix() {
        apr(Rule::expr, "1 < 2");
        apr(Rule::expr, "2 > 1");
        apr(Rule::expr, "1 + 5 < 7");
        apr(Rule::expr, "1 < 2 && 3 < 4");
        apr(Rule::expr, "1 < 2 and 3 < 4");
        apr(Rule::expr, "10 == 10 and 8 == 8");
    }

    #[test]
    fn test_comment() {
        ap("x = 10; // foo");
        ap("x = /* bar */ 10;");
    }

    #[test]
    fn test_macros() {
        ap("#macro TEST 1");
        ap("#macro TEST (5 + 20)");
    }

    #[test]
    fn test_blanks() {
        ap(";");
        ap(";;");
        ap("{}");
        ap("{}; {}");
        ap("{;;}; {;}");
    }

    #[test]
    fn test_control_flow() {
        apr(Rule::if_stmt, "if (true);");
        apr(Rule::if_stmt, "if (true) x = 10; else x = 20;");
        apr(Rule::if_stmt, "if true x = 10 else x = 20");

        apr(Rule::with_stmt, "with (_inst) {}");
        apr(Rule::with_stmt, "with (_inst);");
        apr(Rule::with_stmt, "with (_inst) x = 10;");
        apr(Rule::with_stmt, "with (_inst) { a = 1; b = 2; }");

        apr(Rule::while_stmt, "while (cond);");
        apr(Rule::while_stmt, "while (cond) {}");

        apr(Rule::for_stmt, "for (;;);");
        apr(Rule::for_stmt, "for (var i = 0; expr; expr);");
        apr(Rule::for_stmt, "for (var i = 0; foo; bar) { ok = 5; }");
        apr(Rule::for_stmt, "for (var i = 0; i < 10; i++) { x += 1; y += 2; }");
    }
}
