use crate::rust::CommentType::OuterLineDoc;
use crate::rust::{RustType, WithComments};
use crate::{CodeBuffer, Expression, Statement, WithName};

/// An associated type declaration of a trait. (ex: `type Item: Clone;`)
pub struct AssociatedType {
    comments: Vec<String>,
    name: String,
    bounds: Vec<RustType>,
}

impl<S: Into<String>> From<S> for AssociatedType {
    fn from(name: S) -> Self {
        Self {
            comments: Vec::default(),
            name: name.into(),
            bounds: Vec::default(),
        }
    }
}

impl WithComments for AssociatedType {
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

impl WithName for AssociatedType {
    fn name(&self) -> &str {
        self.name.as_str()
    }
}

impl AssociatedType {
    //! Bounds

    /// Gets the bounds.
    #[must_use]
    pub fn bounds(&self) -> &[RustType] {
        self.bounds.as_slice()
    }

    /// Adds the bound.
    pub fn add_bound<T>(&mut self, bound: T)
    where
        T: Into<RustType>,
    {
        self.bounds.push(bound.into());
    }

    /// Adds the bound.
    #[must_use]
    pub fn with_bound<T>(mut self, bound: T) -> Self
    where
        T: Into<RustType>,
    {
        self.add_bound(bound);
        self
    }

    /// Writes the bounds. (ex: `: Send + Sync`)
    fn write_bounds(&self, b: &mut CodeBuffer) {
        if let Some((first, rest)) = self.bounds.split_first() {
            b.write(": ");
            first.write(b);
            for bound in rest {
                b.write(" + ");
                bound.write(b);
            }
        }
    }
}

impl Statement for AssociatedType {
    fn write(&self, b: &mut CodeBuffer, level: usize) {
        self.write_comments(OuterLineDoc, b, level);
        b.indent(level);
        b.write("type ");
        self.write_name(b);
        self.write_bounds(b);
        b.push(';');
        b.end_line();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn associated_type() {
        let t = AssociatedType::from("Item");
        assert_eq!(t.to_code(), "type Item;\n");
    }

    #[test]
    fn associated_type_with_bounds() {
        let t = AssociatedType::from("Context")
            .with_comment(" The context.")
            .with_bound("Send")
            .with_bound("Sync");
        assert_eq!(
            t.to_code(),
            "/// The context.\ntype Context: Send + Sync;\n"
        );
    }
}
