use crate::kotlin::{
    Access, CommentType, Var, WithAccess, WithAnnotations, WithComments, WithVarParams,
};
use crate::{CodeBuffer, Statement, WithStatements};

/// A secondary constructor declaration. (ex: `constructor(x: Int) : this(x, 0)`)
///
/// # Note
/// - A constructor without statements has no body.
#[derive(Default)]
pub struct Constructor {
    comments: Vec<String>,
    annotations: Vec<String>,
    access: Access,
    params: Vec<Var>,

    /// The arguments of the call to the primary constructor.
    delegation: Option<String>,
    statements: Vec<Box<dyn Statement>>,
}

impl Constructor {
    //! Delegation

    /// Gets the optional arguments of the call to the primary constructor.
    #[must_use]
    pub fn delegation(&self) -> Option<&str> {
        self.delegation.as_deref()
    }

    /// Sets the arguments of the call to the primary constructor. (ex: the `x, 0` of `this(x, 0)`)
    pub fn set_delegation<S>(&mut self, delegation: S)
    where
        S: Into<String>,
    {
        self.delegation = Some(delegation.into());
    }

    /// Sets the arguments of the call to the primary constructor. (ex: the `x, 0` of `this(x, 0)`)
    #[must_use]
    pub fn with_delegation<S>(mut self, delegation: S) -> Self
    where
        S: Into<String>,
    {
        self.set_delegation(delegation);
        self
    }
}

impl WithComments for Constructor {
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

impl WithAnnotations for Constructor {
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

impl WithAccess for Constructor {
    fn access(&self) -> Access {
        self.access
    }

    fn set_access(&mut self, access: Access) {
        self.access = access;
    }
}

impl WithVarParams for Constructor {
    fn params(&self) -> &[Var] {
        self.params.as_slice()
    }

    fn add_param<V>(&mut self, param: V)
    where
        V: Into<Var>,
    {
        self.params.push(param.into());
    }
}

impl WithStatements for Constructor {
    fn statements(&self) -> &[Box<dyn Statement>] {
        self.statements.as_slice()
    }

    fn add_boxed_statement(&mut self, statement: Box<dyn Statement>) {
        self.statements.push(statement);
    }
}

impl Statement for Constructor {
    fn write(&self, b: &mut CodeBuffer, level: usize) {
        self.write_comments(CommentType::Doc, b, level);
        self.write_annotations(b, level);
        b.indent(level);
        self.write_access(b);
        b.write("constructor(");
        self.write_params(b);
        b.push(')');
        if let Some(delegation) = &self.delegation {
            b.write(" : this(");
            b.write(delegation);
            b.push(')');
        }
        if !self.statements.is_empty() {
            b.space();
            self.write_curly_statement_block(b, level);
        }
        b.end_line();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_constructor() {
        let c = Constructor::default();
        assert_eq!(c.to_code(), "constructor()\n");
    }

    #[test]
    fn constructor_with_delegation() {
        let c = Constructor::default()
            .with_param(("x", "Int"))
            .with_param(Var::from(("y", "Int")).with_default_value("0"))
            .with_delegation("x, y, null");
        assert_eq!(
            c.to_code(),
            "constructor(x: Int, y: Int = 0) : this(x, y, null)\n"
        );
    }

    #[test]
    fn constructor_with_body() {
        let c = Constructor::default()
            .with_comment(" Creates a point.")
            .with_annotation("Throws(Exception::class)")
            .with_access(Access::Private)
            .with_param(("x", "Int"))
            .with_literal("check(x)");
        let mut b = CodeBuffer::default();
        c.write(&mut b, 1);
        assert_eq!(
            b.peek(),
            "    /**\n     * Creates a point.\n     */\n    @Throws(Exception::class)\n    private constructor(x: Int) {\n        check(x)\n    }\n"
        );
    }
}
