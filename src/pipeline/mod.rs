use crate::{
    analyzer::{AnalyzeError, Analyzer},
    ast::Script,
    parser::{Parser, ParserError},
    token::LexError,
};

//TODO add impls for errors
pub fn build_src_to_script(src: &str, mem_limit: Option<usize>) -> Result<Script, CompileError> {
    let mut parser = Parser::new(src).map_err(CompileError::Lex)?;
    let script = parser.parse_script().map_err(CompileError::Parse)?;
    let analyzer = match mem_limit {
        None => Analyzer::new_without_limits(&script).map_err(CompileError::Analyze)?,
        Some(limit) => Analyzer::new_with_limits(&script, limit).map_err(CompileError::Analyze)?,
    };

    analyzer.analyze(&script).map_err(CompileError::Analyze)?;
    Ok(script)
}

#[derive(Debug, Clone, PartialEq)]
pub enum CompileError {
    Lex(LexError),
    Parse(ParserError),
    Analyze(AnalyzeError),
}
