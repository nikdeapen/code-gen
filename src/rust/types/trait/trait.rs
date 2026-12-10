use crate::rust::CommentType::OuterLineDoc;
use crate::rust::{
    Access, AssociatedType, Function, RustType, SignatureDec, WithAccess, WithAttributes,
    WithComments, WithFunctions, WithTraitFunctions,
};
use crate::{CodeBuffer, Expression, IsEmpty, Statement, WithName};

/// A trait declaration.
pub struct Trait {
    comments: Vec<String>,
    attributes: Vec<String>,
    access: Access,
    name: String,
    supertraits: Vec<RustType>,
    associated_types: Vec<AssociatedType>,
    signature_decs: Vec<SignatureDec>,
    functions: Vec<Function>,
}

impl<S: Into<String>> From<S> for Trait {
    fn from(name: S) -> Self {
        Self {
            comments: Vec::default(),
            attributes: Vec::default(),
            access: Access::default(),
            name: name.into(),
            supertraits: Vec::default(),
            associated_types: Vec::default(),
            signature_decs: Vec::default(),
            functions: Vec::default(),
        }
    }
}

impl WithComments for Trait {
    fn comments(&self) -> &[String] {
        self.comments.as_slice()
    }

    fn add_comment<S>(&mut self, comment: S)
    where
        S: Into<String>,
    {
        self.comments.push(comment.into());
    }
}

impl WithAttributes for Trait {
    fn attributes(&self) -> &[String] {
        self.attributes.as_slice()
    }

    fn add_attribute<S>(&mut self, attribute: S)
    where
        S: Into<String>,
    {
        self.attributes.push(attribute.into());
    }
}

impl WithAccess for Trait {
    fn access(&self) -> &Access {
        &self.access
    }

    fn set_access<A>(&mut self, access: A)
    where
        A: Into<Access>,
    {
        self.access = access.into();
    }
}

impl WithName for Trait {
    fn name(&self) -> &str {
        self.name.as_str()
    }
}

impl Trait {
    //! Supertraits

    /// Gets the supertraits.
    #[must_use]
    pub fn supertraits(&self) -> &[RustType] {
        self.supertraits.as_slice()
    }

    /// Adds the supertrait.
    pub fn add_supertrait<T>(&mut self, supertrait: T)
    where
        T: Into<RustType>,
    {
        self.supertraits.push(supertrait.into());
    }

    /// Adds the supertrait.
    #[must_use]
    pub fn with_supertrait<T>(mut self, supertrait: T) -> Self
    where
        T: Into<RustType>,
    {
        self.add_supertrait(supertrait);
        self
    }

    /// Writes the supertraits. (ex: `: Send + Sync`)
    fn write_supertraits(&self, b: &mut CodeBuffer) {
        if let Some((first, rest)) = self.supertraits.split_first() {
            b.write(": ");
            first.write(b);
            for supertrait in rest {
                b.write(" + ");
                supertrait.write(b);
            }
        }
    }
}

impl Trait {
    //! Associated Types

    /// Gets the associated types.
    #[must_use]
    pub fn associated_types(&self) -> &[AssociatedType] {
        self.associated_types.as_slice()
    }

    /// Adds the associated type.
    pub fn add_associated_type<T>(&mut self, associated_type: T)
    where
        T: Into<AssociatedType>,
    {
        self.associated_types.push(associated_type.into());
    }

    /// Adds the associated type.
    #[must_use]
    pub fn with_associated_type<T>(mut self, associated_type: T) -> Self
    where
        T: Into<AssociatedType>,
    {
        self.add_associated_type(associated_type);
        self
    }
}

impl WithTraitFunctions for Trait {
    fn signature_decs(&self) -> &[SignatureDec] {
        self.signature_decs.as_slice()
    }

    fn add_signature_dec<F>(&mut self, function: F)
    where
        F: Into<SignatureDec>,
    {
        self.signature_decs.push(function.into());
    }
}

impl WithFunctions for Trait {
    fn functions(&self) -> &[Function] {
        self.functions.as_slice()
    }

    fn add_function<F>(&mut self, function: F)
    where
        F: Into<Function>,
    {
        self.functions.push(function.into());
    }
}

impl IsEmpty for Trait {
    fn is_empty(&self) -> bool {
        self.associated_types.is_empty()
            && self.functions.is_empty()
            && self.signature_decs.is_empty()
    }
}

impl Statement for Trait {
    fn write(&self, b: &mut CodeBuffer, level: usize) {
        self.write_comments(OuterLineDoc, b, level);
        self.write_attributes(b, level);
        b.indent(level);
        self.write_access(b);
        b.write("trait ");
        self.write_name(b);
        self.write_supertraits(b);
        b.write(" {");
        if self.is_empty() {
            b.push('}');
            b.end_line();
        } else {
            b.end_line();
            for associated_type in self.associated_types() {
                b.end_line();
                associated_type.write(b, level + 1);
            }
            for function in self.signature_decs() {
                b.end_line();
                function.write(b, level + 1);
            }
            for function in self.functions() {
                b.end_line();
                function.write(b, level + 1);
            }
            b.line(level, "}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WithStatements;
    use crate::rust::{
        Receiver, RustType, Signature, WithAttributes, WithComments, WithReceiver, WithResult,
    };

    #[test]
    fn empty_trait() {
        let t = Trait::from("Foo");
        assert_eq!(t.to_code(), "trait Foo {}\n");
    }

    #[test]
    fn trait_with_supertrait() {
        let t = Trait::from("Foo").with_supertrait("Clone");
        assert_eq!(t.to_code(), "trait Foo: Clone {}\n");
    }

    #[test]
    fn trait_with_supertraits() {
        let t = Trait::from("Foo")
            .with_access(Access::Public)
            .with_supertrait("Send")
            .with_supertrait("Sync");
        assert_eq!(t.to_code(), "pub trait Foo: Send + Sync {}\n");
    }

    #[test]
    fn trait_with_signature_dec() {
        let t = Trait::from("Greet")
            .with_access(Access::Public)
            .with_signature_dec(SignatureDec::from(
                Signature::from("greet")
                    .with_receiver(Receiver::Borrowed)
                    .with_result(RustType::from("String")),
            ));
        assert_eq!(
            t.to_code(),
            "pub trait Greet {\n\n    fn greet(&self) -> String;\n}\n"
        );
    }

    #[test]
    fn trait_with_associated_type() {
        let t = Trait::from("Greet")
            .with_associated_type(AssociatedType::from("Context").with_bound("Sync"))
            .with_signature_dec(SignatureDec::from(
                Signature::from("greet").with_receiver(Receiver::Borrowed),
            ));
        assert_eq!(
            t.to_code(),
            "trait Greet {\n\n    type Context: Sync;\n\n    fn greet(&self);\n}\n"
        );
    }

    #[test]
    fn trait_with_signature_dec_attribute() {
        let t = Trait::from("Greet").with_signature_dec(
            SignatureDec::from(Signature::from("greet").with_receiver(Receiver::Borrowed))
                .with_comment(" Greets.")
                .with_attribute("deprecated"),
        );
        assert_eq!(
            t.to_code(),
            "trait Greet {\n\n    /// Greets.\n    #[deprecated]\n    fn greet(&self);\n}\n"
        );
    }

    #[test]
    fn trait_with_function() {
        let t = Trait::from("HasName").with_function(
            Function::from(
                Signature::from("name")
                    .with_receiver(Receiver::Borrowed)
                    .with_result(RustType::from("str").to_ref(crate::rust::Reference::default())),
            )
            .with_semi("\"unnamed\""),
        );
        assert_eq!(
            t.to_code(),
            "trait HasName {\n\n    fn name(&self) -> &str {\n        \"unnamed\";\n    }\n}\n"
        );
    }
}
