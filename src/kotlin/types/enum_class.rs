use crate::kotlin::types::Members;
use crate::kotlin::{
    Access, CommentType, EnumConstant, Function, KotlinType, Object, Property, WithAccess,
    WithAnnotations, WithComments, WithCompanion, WithFunctions, WithProperties, WithSupertypes,
};
use crate::{CodeBuffer, Statement, WithName};

/// An enum class declaration.
pub struct EnumClass {
    comments: Vec<String>,
    annotations: Vec<String>,
    access: Access,
    name: String,

    /// The properties of the primary constructor.
    params: Vec<Property>,
    supertypes: Vec<KotlinType>,
    constants: Vec<EnumConstant>,
    properties: Vec<Property>,
    functions: Vec<Function>,
    companion: Option<Object>,
}

impl<S: Into<String>> From<S> for EnumClass {
    fn from(name: S) -> Self {
        Self {
            comments: Vec::default(),
            annotations: Vec::default(),
            access: Access::default(),
            name: name.into(),
            params: Vec::default(),
            supertypes: Vec::default(),
            constants: Vec::default(),
            properties: Vec::default(),
            functions: Vec::default(),
            companion: None,
        }
    }
}

impl EnumClass {
    //! Params

    /// Gets the properties of the primary constructor.
    #[must_use]
    pub fn params(&self) -> &[Property] {
        self.params.as_slice()
    }

    /// Adds the property to the primary constructor.
    pub fn add_param<P>(&mut self, param: P)
    where
        P: Into<Property>,
    {
        self.params.push(param.into());
    }

    /// Adds the property to the primary constructor.
    #[must_use]
    pub fn with_param<P>(mut self, param: P) -> Self
    where
        P: Into<Property>,
    {
        self.add_param(param);
        self
    }
}

impl EnumClass {
    //! Constants

    /// Gets the constants.
    #[must_use]
    pub fn constants(&self) -> &[EnumConstant] {
        self.constants.as_slice()
    }

    /// Adds the constant.
    pub fn add_constant<C>(&mut self, constant: C)
    where
        C: Into<EnumConstant>,
    {
        self.constants.push(constant.into());
    }

    /// Adds the constant.
    #[must_use]
    pub fn with_constant<C>(mut self, constant: C) -> Self
    where
        C: Into<EnumConstant>,
    {
        self.add_constant(constant);
        self
    }
}

impl WithComments for EnumClass {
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

impl WithAnnotations for EnumClass {
    fn annotations(&self) -> &[String] {
        self.annotations.as_slice()
    }

    fn add_annotation<S>(&mut self, annotation: S)
    where
        S: Into<String>,
    {
        self.annotations.push(annotation.into());
    }
}

impl WithAccess for EnumClass {
    fn access(&self) -> Access {
        self.access
    }

    fn set_access(&mut self, access: Access) {
        self.access = access;
    }
}

impl WithName for EnumClass {
    fn name(&self) -> &str {
        self.name.as_str()
    }
}

impl WithSupertypes for EnumClass {
    fn supertypes(&self) -> &[KotlinType] {
        self.supertypes.as_slice()
    }

    fn add_supertype<T>(&mut self, supertype: T)
    where
        T: Into<KotlinType>,
    {
        self.supertypes.push(supertype.into());
    }
}

impl WithProperties for EnumClass {
    fn properties(&self) -> &[Property] {
        self.properties.as_slice()
    }

    fn add_property<P>(&mut self, property: P)
    where
        P: Into<Property>,
    {
        self.properties.push(property.into());
    }
}

impl WithFunctions for EnumClass {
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

impl WithCompanion for EnumClass {
    fn companion(&self) -> Option<&Object> {
        self.companion.as_ref()
    }

    fn set_companion(&mut self, companion: Object) {
        self.companion = Some(companion);
    }
}

impl Statement for EnumClass {
    fn write(&self, b: &mut CodeBuffer, level: usize) {
        self.write_comments(CommentType::Doc, b, level);
        self.write_annotations(b, level);
        b.indent(level);
        self.write_access(b);
        b.write("enum class ");
        self.write_name(b);
        if !self.params.is_empty() {
            b.push('(');
            b.end_line();
            for param in &self.params {
                param.write_param(b, level + 1);
            }
            b.indent(level);
            b.push(')');
        }
        self.write_supertypes(b);
        let members: Members = Members {
            is_enum: true,
            enum_constants: &self.constants,
            properties: &self.properties,
            functions: &self.functions,
            companion: self.companion.as_ref(),
            ..Members::default()
        };
        members.write(b, level);
        b.end_line();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kotlin::{Modifier, WithExpression, WithModifiers};

    #[test]
    fn empty_enum_class() {
        let e = EnumClass::from("Empty");
        assert_eq!(e.to_code(), "enum class Empty\n");
    }

    #[test]
    fn enum_class_with_constants() {
        let e = EnumClass::from("Color")
            .with_constant("RED")
            .with_constant("GREEN");
        assert_eq!(e.to_code(), "enum class Color {\n    RED,\n    GREEN\n}\n");
    }

    #[test]
    fn enum_class_with_members() {
        let e = EnumClass::from("Color")
            .with_comment(" A color.")
            .with_access(Access::Internal)
            .with_param(Property::from(("code", "Int")).with_access(Access::Private))
            .with_supertype("Coded")
            .with_constant(EnumConstant::from("RED").with_argument("1"))
            .with_constant(EnumConstant::from("GREEN").with_argument("2"))
            .with_function(
                Function::from("code")
                    .with_modifier(Modifier::Override)
                    .with_expression("code"),
            );
        assert_eq!(
            e.to_code(),
            "/**\n * A color.\n */\ninternal enum class Color(\n    private val code: Int,\n) : Coded {\n    RED(1),\n    GREEN(2);\n\n    override fun code() = code\n}\n"
        );
    }

    #[test]
    fn enum_class_without_constants() {
        let e = EnumClass::from("None").with_function(Function::from("f"));
        assert_eq!(
            e.to_code(),
            "enum class None {\n    ;\n\n    fun f() {}\n}\n"
        );
    }
}
