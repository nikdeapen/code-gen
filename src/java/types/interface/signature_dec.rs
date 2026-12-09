use crate::java::{CommentType, Signature, WithAnnotations, WithComments, WithSignature};
use crate::{CodeBuffer, Statement};

/// A function signature declaration.
pub struct SignatureDec {
    comments: Vec<String>,
    annotations: Vec<String>,
    signature: Signature,
}

impl<S: Into<Signature>> From<S> for SignatureDec {
    fn from(signature: S) -> Self {
        Self {
            comments: Vec::default(),
            annotations: Vec::default(),
            signature: signature.into(),
        }
    }
}

impl WithComments for SignatureDec {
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

impl WithAnnotations for SignatureDec {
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

impl WithSignature for SignatureDec {
    fn signature(&self) -> &Signature {
        &self.signature
    }
}

impl Statement for SignatureDec {
    fn write(&self, b: &mut CodeBuffer, level: usize) {
        self.write_comments(CommentType::Doc, b, level);
        self.write_annotations(b, level);
        b.indent(level);
        self.write_signature(b);
        b.push(';');
        b.end_line();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::java::{JavaPrimitive, WithResult};

    #[test]
    fn simple_signature_dec() {
        let d: SignatureDec = SignatureDec::from("reset");
        assert_eq!(d.to_code(), "void reset();\n");
    }

    #[test]
    fn signature_dec_with_comment() {
        let d: SignatureDec =
            SignatureDec::from(Signature::from("x").with_result(JavaPrimitive::Int))
                .with_comment(" Gets the x.");
        let mut b: CodeBuffer = CodeBuffer::default();
        d.write(&mut b, 1);
        assert_eq!(
            b.peek(),
            "    /**\n     * Gets the x.\n     */\n    int x();\n"
        );
    }

    #[test]
    fn signature_dec_with_annotations() {
        let d: SignatureDec = SignatureDec::from("reset")
            .with_comment(" Resets it.")
            .with_annotation("Deprecated");
        assert_eq!(
            d.to_code(),
            "/**\n * Resets it.\n */\n@Deprecated\nvoid reset();\n"
        );
    }
}
