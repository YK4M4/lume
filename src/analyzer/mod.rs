use std::collections::{HashMap, hash_map::Entry};

use crate::ast::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SymbolKind {
    In,
    State,
    Out,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Symbol {
    pub name: String,
    pub ty: Type,
    pub kind: SymbolKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnalyzeError {
    DuplicateSymbol {
        name: String,
    },
    UnknownSymbol {
        name: String,
    },
    MissingInit {
        name: String,
    },
    ForbiddenInit {
        name: String,
    },
    MemoryLimitExceeded {
        used: usize,
        limit: usize,
    },
    OutArityMismatch {
        expected: usize,
        found: usize,
    },
    TypeMismatch {
        expected: Type,
        found: Type,
        about: String,
    },
}

pub struct Analyzer {
    symbols: HashMap<String, Symbol>,
    mem_limit: Option<usize>,
}

impl Analyzer {
    pub fn new_without_limits(script: &Script) -> Result<Self, AnalyzeError> {
        let mut symbols: HashMap<String, Symbol> = HashMap::new();
        let mem_limit = None;

        Self::register_fields(&script.in_fields, &mut symbols, SymbolKind::In)?;
        Self::register_fields(&script.state_fields, &mut symbols, SymbolKind::State)?;
        Self::register_fields(&script.out_fields, &mut symbols, SymbolKind::Out)?;

        Ok(Analyzer { symbols, mem_limit })
    }

    pub fn new_with_limits(script: &Script, limit: usize) -> Result<Self, AnalyzeError> {
        let mut out = Self::new_without_limits(script)?;
        let mut used_mem = 0usize;
        for sym in out.symbols.values() {
            used_mem += sym.ty.size();
        }

        if used_mem > limit {
            return Err(AnalyzeError::MemoryLimitExceeded {
                used: used_mem,
                limit,
            });
        }

        out.mem_limit = Some(limit);

        Ok(out)
    }

    pub fn analyze(&self, script: &Script) -> Result<(), AnalyzeError> {
        for stmt in &script.run_block {
            match stmt {
                Stmt::Assign { target, value } => {
                    let Some(sym) = self.symbols.get(target) else {
                        return Err(AnalyzeError::UnknownSymbol {
                            name: target.clone(),
                        });
                    };

                    if let Some(t) = self.infer_expr(value)?
                        && t != sym.ty
                    {
                        return Err(AnalyzeError::TypeMismatch {
                            expected: sym.ty.clone(),
                            found: t,
                            about: format!("in assign {}", target),
                        });
                    }
                }
                Stmt::Out(arr) => {
                    if arr.len() != script.out_fields.len() {
                        return Err(AnalyzeError::OutArityMismatch {
                            expected: script.out_fields.len(),
                            found: arr.len(),
                        });
                    }
                    for (expr, Field { ty, name, .. }) in arr.iter().zip(&script.out_fields) {
                        let found = self.infer_expr(expr)?;
                        if let Some(t) = found
                            && &t != ty
                        {
                            return Err(AnalyzeError::TypeMismatch {
                                expected: ty.clone(),
                                found: t,
                                about: format!("in out-field {}", name),
                            });
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

impl Analyzer {
    fn write_to_hash(
        fd: &Field,
        symbols: &mut HashMap<String, Symbol>,
        symbol_kind: SymbolKind,
    ) -> Result<(), AnalyzeError> {
        if let Entry::Vacant(slot) = symbols.entry(fd.name.clone()) {
            slot.insert(Symbol {
                name: fd.name.clone(),
                ty: fd.ty.clone(),
                kind: symbol_kind,
            });
        } else {
            return Err(AnalyzeError::DuplicateSymbol {
                name: fd.name.clone(),
            });
        }
        Ok(())
    }

    fn register_fields(
        fields: &[Field],
        symbols: &mut HashMap<String, Symbol>,
        symbol_kind: SymbolKind,
    ) -> Result<(), AnalyzeError> {
        for fd in fields {
            if fd.init.is_some() && matches!(symbol_kind, SymbolKind::In | SymbolKind::Out) {
                return Err(AnalyzeError::ForbiddenInit {
                    name: fd.name.clone(),
                });
            }

            if fd.init.is_none() && matches!(symbol_kind, SymbolKind::State) {
                return Err(AnalyzeError::MissingInit {
                    name: fd.name.clone(),
                });
            }

            Self::write_to_hash(fd, symbols, symbol_kind)?;
        }
        Ok(())
    }

    fn infer_expr(&self, e: &Expr) -> Result<Option<Type>, AnalyzeError> {
        match e {
            Expr::Int(_) => Ok(None),
            Expr::Ident(name) => match self.symbols.get(name) {
                Some(sym) => Ok(Some(sym.ty.clone())),
                None => Err(AnalyzeError::UnknownSymbol { name: name.clone() }),
            },
            Expr::Binary { left, op: _, right } => {
                let lt = self.infer_expr(left)?;
                let rt = self.infer_expr(right)?;
                match (&lt, &rt) {
                    (Some(a), Some(b)) if a != b => Err(AnalyzeError::TypeMismatch {
                        expected: a.clone(),
                        found: b.clone(),
                        about: "in bin".into(),
                    }),
                    (Some(_), _) => Ok(lt),
                    (_, Some(_)) => Ok(rt),
                    (None, None) => Ok(None),
                }
            }
        }
    }
}
