use crate::kotlin::{KotlinType, WithKotlinType};
use crate::{CodeBuffer, Expression, WithName};

/// A name with an associated Kotlin type.
#[derive(Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct Var {
    name: String,
    kotlin_type: KotlinType,

    /// The default value, when the var is a parameter.
    default_value: Option<String>,
}

impl<S: Into<String>, T: Into<KotlinType>> From<(S, T)> for Var {
    fn from(tuple: (S, T)) -> Self {
        Self {
            name: tuple.0.into(),
            kotlin_type: tuple.1.into(),
            default_value: None,
        }
    }
}

impl Var {
    //! Default Value

    /// Gets the optional default value, which is written when the var is a parameter.
    #[must_use]
    pub fn default_value(&self) -> Option<&str> {
        self.default_value.as_deref()
    }

    /// Sets the default value of a parameter. (ex: the `0` of `count: Int = 0`)
    pub fn set_default_value<S>(&mut self, default_value: S)
    where
        S: Into<String>,
    {
        self.default_value = Some(default_value.into());
    }

    /// Sets the default value of a parameter. (ex: the `0` of `count: Int = 0`)
    #[must_use]
    pub fn with_default_value<S>(mut self, default_value: S) -> Self
    where
        S: Into<String>,
    {
        self.set_default_value(default_value);
        self
    }
}

impl WithName for Var {
    fn name(&self) -> &str {
        self.name.as_str()
    }
}

impl WithKotlinType for Var {
    fn kotlin_type(&self) -> &KotlinType {
        &self.kotlin_type
    }
}

impl Var {
    //! Write

    /// Writes the var as a parameter, with its default value.
    pub(crate) fn write_param(&self, b: &mut CodeBuffer) {
        self.write(b);
        if let Some(default_value) = &self.default_value {
            b.write(" = ");
            b.write(default_value);
        }
    }
}

impl Expression for Var {
    fn write(&self, b: &mut CodeBuffer) {
        self.write_name(b);
        b.write(": ");
        self.write_kotlin_type(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn var_expression() {
        let v = Var::from(("count", "Int"));
        assert_eq!(v.to_code(), "count: Int");
    }

    #[test]
    fn var_with_kotlin_type() {
        let v = Var::from(("names", KotlinType::from("List").with_generic("String")));
        assert_eq!(v.to_code(), "names: List<String>");
    }

    #[test]
    fn var_default_value_only_as_param() {
        let v = Var::from(("count", "Int")).with_default_value("0");
        assert_eq!(v.default_value(), Some("0"));
        assert_eq!(v.to_code(), "count: Int");
        let mut b = CodeBuffer::default();
        v.write_param(&mut b);
        assert_eq!(b.peek(), "count: Int = 0");
    }
}
