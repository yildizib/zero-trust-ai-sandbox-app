//! The shape a tool accepts its arguments in (design 2.4, step 2).

use serde_json::Value;

/// The kind of value a field holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    String,
    Integer,
    Boolean,
}

impl Kind {
    fn accepts(self, value: &Value) -> bool {
        match self {
            Self::String => value.is_string(),
            Self::Integer => value.is_i64() || value.is_u64(),
            Self::Boolean => value.is_boolean(),
        }
    }
}

#[derive(Debug, Clone)]
struct Field {
    name: String,
    kind: Kind,
    required: bool,
}

/// The fields of an argument object. Arguments with a field that is not listed are refused.
#[derive(Debug, Clone, Default)]
pub struct Schema {
    fields: Vec<Field>,
}

impl Schema {
    /// A schema with no fields yet: only `{}` matches it.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a field that must be there.
    #[must_use]
    pub fn required(self, name: &str, kind: Kind) -> Self {
        self.field(name, kind, true)
    }

    /// Adds a field that may be left out.
    #[must_use]
    pub fn optional(self, name: &str, kind: Kind) -> Self {
        self.field(name, kind, false)
    }

    fn field(mut self, name: &str, kind: Kind, required: bool) -> Self {
        self.fields.push(Field {
            name: name.to_owned(),
            kind,
            required,
        });
        self
    }

    /// Whether `arguments` match the schema.
    pub fn accepts(&self, arguments: &Value) -> bool {
        let Some(object) = arguments.as_object() else {
            return false;
        };
        let known = object.iter().all(|(name, value)| {
            self.fields
                .iter()
                .any(|field| field.name == *name && field.kind.accepts(value))
        });
        known
            && self
                .fields
                .iter()
                .all(|field| !field.required || object.contains_key(&field.name))
    }
}
