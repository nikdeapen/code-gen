use crate::kotlin::{CommentType, WithAnnotations, WithComments};
use crate::{CodeBuffer, Statement, WithName};

/// A constant of an enum class. (ex: `RED(1)`)
///
/// # Note
/// - The comma or the semicolon after it is written by its enum class.
#[derive(Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct EnumConstant {
    comments: Vec<String>,
    annotations: Vec<String>,
    name: String,
    arguments: Vec<String>,
}

impl<S: Into<String>> From<S> for EnumConstant {
    fn from(name: S) -> Self {
        Self {
            comments: Vec::default(),
            annotations: Vec::default(),
            name: name.into(),
            arguments: Vec::default(),
        }
    }
}

impl EnumConstant {
    //! Arguments

    /// Gets the arguments of the call to the constructor of the enum class.
    #[must_use]
    pub fn arguments(&self) -> &[String] {
        self.arguments.as_slice()
    }

    /// Adds the argument of the call to the constructor of the enum class.
    pub fn add_argument<S>(&mut self, argument: S)
    where
        S: Into<String>,
    {
        self.arguments.push(argument.into());
    }

    /// Adds the argument of the call to the constructor of the enum class.
    #[must_use]
    pub fn with_argument<S>(mut self, argument: S) -> Self
    where
        S: Into<String>,
    {
        self.add_argument(argument);
        self
    }
}

impl WithComments for EnumConstant {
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

impl WithAnnotations for EnumConstant {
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

impl WithName for EnumConstant {
    fn name(&self) -> &str {
        self.name.as_str()
    }
}

impl Statement for EnumConstant {
    /// Writes the constant, without a line-ending.
    fn write(&self, b: &mut CodeBuffer, level: usize) {
        self.write_comments(CommentType::Doc, b, level);
        self.write_annotations(b, level);
        b.indent(level);
        self.write_name(b);
        if !self.arguments.is_empty() {
            b.push('(');
            b.write(self.arguments.join(", ").as_str());
            b.push(')');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_without_arguments() {
        let c = EnumConstant::from("RED");
        assert_eq!(c.to_code(), "RED");
    }

    #[test]
    fn constant_with_arguments() {
        let c = EnumConstant::from("RED")
            .with_comment(" The red case.")
            .with_annotation("Deprecated(\"Use blue.\")")
            .with_argument("1")
            .with_argument("\"Red\"");
        let mut b = CodeBuffer::default();
        c.write(&mut b, 1);
        assert_eq!(
            b.peek(),
            "    /**\n     * The red case.\n     */\n    @Deprecated(\"Use blue.\")\n    RED(1, \"Red\")"
        );
    }
}
