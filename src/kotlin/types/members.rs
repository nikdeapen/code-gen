use crate::kotlin::{
    Constructor, EnumConstant, Function, NestedType, Object, Property, SignatureDec,
};
use crate::{Block, CodeBuffer, Statement, WithStatements};

/// The members of a class, an interface, an object or an enum class.
#[derive(Default)]
pub(super) struct Members<'a> {
    /// Whether the members are of an enum class, which ends its constants with a semicolon.
    pub(super) is_enum: bool,
    pub(super) enum_constants: &'a [EnumConstant],
    pub(super) properties: &'a [Property],
    pub(super) init_blocks: &'a [Block],
    pub(super) constructors: &'a [Constructor],
    pub(super) signature_decs: &'a [SignatureDec],
    pub(super) functions: &'a [Function],
    pub(super) companion: Option<&'a Object>,
    pub(super) nested_types: &'a [NestedType],
}

impl Members<'_> {
    //! Write

    /// Writes the curly-bracketed members, after the header of their type at the `level`.
    ///
    /// # Note
    /// - A type with no members has no brackets.
    /// - An empty line splits the members, except properties that are each on one line.
    pub(super) fn write(&self, b: &mut CodeBuffer, level: usize) {
        if self.is_empty() {
            return;
        }
        b.write(" {");
        b.end_line();
        let start: usize = b.len();
        self.write_enum_constants(b, level);
        let mut previous: Option<&Property> = None;
        for property in self.properties {
            if previous.is_some_and(|previous| previous.spans_lines() || property.spans_lines()) {
                b.end_line();
            } else if previous.is_none() {
                self.split(b, start);
            }
            property.write(b, level + 1);
            previous = Some(property);
        }
        for init_block in self.init_blocks {
            self.split(b, start);
            b.indent(level + 1);
            b.write("init ");
            init_block.write_curly_statement_block(b, level + 1);
            b.end_line();
        }
        for constructor in self.constructors {
            self.split(b, start);
            constructor.write(b, level + 1);
        }
        for signature_dec in self.signature_decs {
            self.split(b, start);
            signature_dec.write(b, level + 1);
        }
        for function in self.functions {
            self.split(b, start);
            function.write(b, level + 1);
        }
        if let Some(companion) = self.companion {
            self.split(b, start);
            companion.write_companion(b, level + 1);
        }
        for nested_type in self.nested_types {
            self.split(b, start);
            nested_type.write(b, level + 1);
        }
        b.indent(level);
        b.push('}');
    }

    /// Writes the enum constants, separated by commas.
    ///
    /// # Note
    /// - A semicolon ends the constants when other members follow them, even with no constants.
    fn write_enum_constants(&self, b: &mut CodeBuffer, level: usize) {
        let has_members: bool = !self.is_empty_without_constants();
        for (index, constant) in self.enum_constants.iter().enumerate() {
            constant.write(b, level + 1);
            if index + 1 < self.enum_constants.len() {
                b.push(',');
            } else if has_members {
                b.push(';');
            }
            b.end_line();
        }
        if self.enum_constants.is_empty() && has_members && self.is_enum {
            b.line(level + 1, ";");
        }
    }

    /// Checks if there are no members.
    fn is_empty(&self) -> bool {
        self.enum_constants.is_empty() && self.is_empty_without_constants()
    }

    /// Checks if there are no members other than enum constants.
    fn is_empty_without_constants(&self) -> bool {
        self.properties.is_empty()
            && self.init_blocks.is_empty()
            && self.constructors.is_empty()
            && self.signature_decs.is_empty()
            && self.functions.is_empty()
            && self.companion.is_none()
            && self.nested_types.is_empty()
    }

    /// Writes an empty line if a member was written since the `start` of the members.
    fn split(&self, b: &mut CodeBuffer, start: usize) {
        if b.len() > start {
            b.end_line();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WithStatements;
    use crate::kotlin::{Class, WithComments, WithFunctions};

    /// Writes the `members` after a header at the indent `level`.
    fn code(members: &Members<'_>, level: usize) -> String {
        let mut b = CodeBuffer::default();
        members.write(&mut b, level);
        b.into()
    }

    #[test]
    fn no_members() {
        assert_eq!(code(&Members::default(), 0), "");
    }

    #[test]
    fn properties_on_one_line_each() {
        let properties = [Property::from(("x", "Int")), Property::from(("y", "Int"))];
        let members = Members {
            properties: &properties,
            ..Members::default()
        };
        assert_eq!(code(&members, 0), " {\n    val x: Int\n    val y: Int\n}");
    }

    #[test]
    fn properties_that_span_lines() {
        let properties = [
            Property::from(("x", "Int")),
            Property::from(("y", "Int")).with_comment(" The y."),
            Property::from(("z", "Int")),
        ];
        let members = Members {
            properties: &properties,
            ..Members::default()
        };
        assert_eq!(
            code(&members, 0),
            " {\n    val x: Int\n\n    /**\n     * The y.\n     */\n    val y: Int\n\n    val z: Int\n}"
        );
    }

    #[test]
    fn functions_without_properties() {
        let functions = [Function::from("f"), Function::from("g")];
        let members = Members {
            functions: &functions,
            ..Members::default()
        };
        assert_eq!(code(&members, 0), " {\n    fun f() {}\n\n    fun g() {}\n}");
    }

    #[test]
    fn all_members_in_order() {
        let properties = [Property::from(("x", "Int"))];
        let signature_decs = [SignatureDec::from("f")];
        let functions = [Function::from("g").with_literal("f()")];
        let companion = Object::default().with_function(Function::from("h"));
        let nested_types = [NestedType::from(Class::from("A"))];
        let members = Members {
            properties: &properties,
            signature_decs: &signature_decs,
            functions: &functions,
            companion: Some(&companion),
            nested_types: &nested_types,
            ..Members::default()
        };
        assert_eq!(
            code(&members, 1),
            " {\n        val x: Int\n\n        fun f()\n\n        fun g() {\n            f()\n        }\n\n        companion object {\n            fun h() {}\n        }\n\n        class A\n    }"
        );
    }
}
