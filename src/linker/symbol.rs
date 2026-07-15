use std::collections::HashMap;

use crate::elf::symbol::SYMBOL_UNDEFINED;
use crate::error::{LinkerError, Result};

use super::Linker;
use super::output::ResolvedSymbol;

impl Linker {
    pub fn resolve_symbols(&self) -> Result<HashMap<String, ResolvedSymbol>> {
        let mut resolved_symbols: HashMap<String, ResolvedSymbol> = HashMap::new();
        let mut duplicate_symbols = vec![];

        for (obj_index, obj) in self.objects.iter().enumerate() {
            for (symbol_index, symbol) in obj.symbols.iter().enumerate() {
                // Exclude null symbol
                if symbol_index == 0 {
                    continue;
                }

                let new_symbol = ResolvedSymbol {
                    name: symbol.name.clone(),
                    value: symbol.value,
                    size: symbol.size,
                    info: symbol.info,
                    section_index: symbol.shndx,
                    object_index: obj_index,
                    is_defined: symbol.shndx != SYMBOL_UNDEFINED,
                };

                if let Some(existing) = resolved_symbols.get(&symbol.name) {
                    if new_symbol.is_defined && existing.is_defined {
                        if new_symbol.is_stronger_than(existing) {
                            resolved_symbols.insert(symbol.name.clone(), new_symbol);
                        } else {
                            duplicate_symbols.push(symbol.name.clone());
                        }
                    } else if new_symbol.is_defined && !existing.is_defined {
                        resolved_symbols.insert(symbol.name.clone(), new_symbol);
                    }
                } else {
                    resolved_symbols.insert(symbol.name.clone(), new_symbol);
                }
            }
        }

        if !duplicate_symbols.is_empty() {
            return Err(LinkerError::DuplicateSymbol {
                symbols: duplicate_symbols,
            });
        }

        let unresolved_symbols: Vec<_> = resolved_symbols
            .values()
            .filter_map(|symbol| {
                if symbol.is_defined {
                    return None;
                }
                Some(symbol.name.clone())
            })
            .collect();

        if !unresolved_symbols.is_empty() {
            return Err(LinkerError::UnresolvedSymbols {
                symbols: unresolved_symbols,
            });
        }

        Ok(resolved_symbols)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Elf;

    #[test]
    fn resolve_symbols_returns_resolved_symbols() {
        let main_o = include_bytes!("../parser/fixtures/main.o");
        let sub_o = include_bytes!("../parser/fixtures/sub.o");

        let mut linker = Linker::default();
        linker.add_object("main.o".to_string(), Elf::parse(main_o).unwrap());
        linker.add_object("sub,o".to_string(), Elf::parse(sub_o).unwrap());

        let resolved = linker.resolve_symbols().unwrap();

        let start = resolved.get("_start").unwrap();
        assert!(start.is_defined);
        assert_eq!(start.object_index, 0); // main.o

        let x = resolved.get("x").unwrap();
        assert!(x.is_defined);
        assert_eq!(x.object_index, 1);
    }

    #[test]
    fn resolve_symbols_returns_error_when_symbol_unresolved() {
        let main_o = include_bytes!("../parser/fixtures/main.o");

        let mut linker = Linker::default();
        linker.add_object("main.o".to_string(), Elf::parse(main_o).unwrap());

        let result = linker.resolve_symbols();
        assert!(matches!(result, Err(LinkerError::UnresolvedSymbols { .. })));
    }
}
