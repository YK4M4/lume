use crate::pipeline::{CompileError, build_src_to_script};

use super::*;

#[test]
fn error_duplicate_sym_1() {
    let src = r#"
        in:
            input: i32;
        out:
            input: i32;
        run:
        "#;

    let test = build_src_to_script(src, None);

    assert_eq!(
        test,
        Err(CompileError::Analyze(AnalyzeError::DuplicateSymbol {
            name: "input".into()
        }))
    )
}

#[test]
fn error_missing_init_1() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:i32;
state:
    avg_speed:i32;
out:
    data_board_speed:i32;
    avg_speed_out:i32;
run:
    speed_1 = speed_1 + speed_2;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1, avg_speed_out);
        "#;

    let test = build_src_to_script(src, None);

    assert_eq!(
        test,
        Err(CompileError::Analyze(AnalyzeError::MissingInit {
            name: "avg_speed".into()
        }))
    )
}

#[test]
fn error_forbidden_init_1() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:i32= 2;
state:
    avg_speed:i32 = 1;
out:
    data_board_speed:i32;
    avg_speed_out:i32;
run:
    speed_1 = speed_1 + speed_2;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1, avg_speed_out);
        "#;

    let test = build_src_to_script(src, None);

    assert_eq!(
        test,
        Err(CompileError::Analyze(AnalyzeError::ForbiddenInit {
            name: "speed_2".into()
        }))
    )
}

#[test]
fn error_memory_limit_1() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:i32;
state:
    avg_speed:i32 = 1;
out:
    data_board_speed:i32;
    avg_speed_out:i32;
run:
    speed_1 = speed_1 + speed_2;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1, avg_speed_out);
        "#;

    let test = build_src_to_script(src, Some(2));

    assert_eq!(
        test,
        Err(CompileError::Analyze(AnalyzeError::MemoryLimitExceeded {
            used: 20,
            limit: 2
        }))
    )
}

#[test]
fn error_unknown_symbol_1() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:i32;
state:
    avg_speed:i32 = 1;
out:
    data_board_speed:i32;
    avg_speed_out:i32;
run:
    speed_1 = speed_1 + speed_2;
    a = 1;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1, avg_speed_out);
        "#;

    let test = build_src_to_script(src, None);
    assert_eq!(
        test,
        Err(CompileError::Analyze(AnalyzeError::UnknownSymbol {
            name: "a".into()
        }))
    )
}

#[test]
fn error_unknown_symbol_2() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:i32;
state:
    avg_speed:i32 = 1;
out:
    data_board_speed:i32;
    avg_speed_out:i32;
run:
    speed_1 = speed_1 + speed_2 + a;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1, avg_speed_out);
        "#;

    let test = build_src_to_script(src, None);
    assert_eq!(
        test,
        Err(CompileError::Analyze(AnalyzeError::UnknownSymbol {
            name: "a".into()
        }))
    )
}

#[test]
fn error_out_arity_mismatch_1() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:i32;
state:
    avg_speed:i32 = 1;
out:
    data_board_speed:i32;
    avg_speed_out:i32;
run:
    speed_1 = speed_1 + speed_2;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1);
        "#;

    let test = build_src_to_script(src, None);
    assert_eq!(
        test,
        Err(CompileError::Analyze(AnalyzeError::OutArityMismatch {
            expected: 2,
            found: 1
        }))
    )
}

#[test]
fn error_type_mismath_1() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:u8;
state:
    avg_speed:i32 = 1;
out:
    data_board_speed:i32;
    avg_speed_out:i32;
run:
    speed_1 = speed_1 + speed_2;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1, avg_speed_out);
        "#;

    let test = build_src_to_script(src, None);
    assert_eq!(
        test,
        Err(CompileError::Analyze(AnalyzeError::TypeMismatch {
            expected: Type::I32,
            found: Type::U8,
            about: "in bin".into()
        }))
    )
}

#[test]
fn error_type_mismath_2() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:i32;
state:
    avg_speed:i32 = 1;
out:
    data_board_speed:u32;
    avg_speed_out:i32;
run:
    speed_1 = speed_1 + speed_2;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1, avg_speed_out);
        "#;

    let test = build_src_to_script(src, None);
    assert_eq!(
        test,
        Err(CompileError::Analyze(AnalyzeError::TypeMismatch {
            expected: Type::U32,
            found: Type::I32,
            about: "in out field data_board_speed".into()
        }))
    )
}

#[test]
fn error_type_mismath_3() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:i32;
    a:u32;
state:
    avg_speed:i32 = speed_1;
out:
    data_board_speed:i32;
    avg_speed_out:i32;
run:
    a = speed_1;
    speed_1 = speed_1 + speed_2;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1, avg_speed_out);
        "#;

    let test = build_src_to_script(src, None);
    assert_eq!(
        test,
        Err(CompileError::Analyze(AnalyzeError::TypeMismatch {
            expected: Type::U32,
            found: Type::I32,
            about: "in assign a".into()
        }))
    )
}

#[test]
fn ok_analyzer() {
    let src = r#"
in:
    speed_1:i32;
    speed_2:i32;
state:
    avg_speed:i32 = speed_1;
out:
    data_board_speed:i32;
    avg_speed_out:i32;
    some_data: u32;
run:
    speed_1 = speed_1 + speed_2;
    avg_speed_out = (avg_speed + speed_1) / 2;
    -> (speed_1, avg_speed_out, 4);
        "#;

    let test = build_src_to_script(src, None);
    assert!(test.is_ok());
}
