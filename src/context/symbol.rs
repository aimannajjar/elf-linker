use crate::{
    context::{InputObjectId, InputSectionId},
    parsed::symbol::{ParsedSymbol, SymbolBinding, SymbolDefinition, SymbolType},
};

#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
pub(crate) enum SymbolId {
    ObjectSymbol(InputObjectId, u32),
    LinkerSymbol(u64),
}

#[derive(Debug, Default)]
pub(crate) struct Symbol {
    pub(crate) name: String,
    pub(crate) value: u64,
    pub(crate) _alignment: u64, /* TODO: enforce alignment requirement */
    pub(crate) size: u64,
    pub(crate) symbol_type: SymbolType,
    pub(crate) definition: SymbolDefinition,
    pub(crate) binding: SymbolBinding,
    pub(crate) section: Option<InputSectionId>,
}

impl Symbol {
    pub(crate) fn is_defined(&self) -> bool {
        self.definition.is_defined()
    }

    pub(crate) fn is_undefined(&self) -> bool {
        self.definition.is_undefined()
    }

    pub(crate) fn is_common(&self) -> bool {
        self.definition.is_common()
    }

    pub(crate) fn is_local(&self) -> bool {
        self.binding.is_local()
    }

    pub(crate) fn is_global(&self) -> bool {
        self.binding.is_global()
    }

    pub(crate) fn is_weak(&self) -> bool {
        self.binding.is_weak()
    }

    pub(crate) fn display_header() -> String {
        format!("{:<25} {:<8} {:<6} {:10}", "NAME", "VALUE", "SIZE", "TYPE",)
    }
}

impl From<ParsedSymbol> for Symbol {
    fn from(value: ParsedSymbol) -> Self {
        Symbol {
            name: value.name,
            value: value.value,
            _alignment: value.alignment,
            size: value.size,
            symbol_type: value.symbol_type,
            definition: value.definition,
            binding: value.binding,
            section: None,
        }
    }
}

impl std::fmt::Display for Symbol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:25} {:08X} {:06X} {:10}",
            self.name,
            self.value,
            self.size,
            format!("{:?}", self.symbol_type),
        )
    }
}
