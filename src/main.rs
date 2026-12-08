//! Minimal reproduction: where `#[schema(extensions(...))]` on a named struct field ends up in the generated
//! schema, for different field types. Run `cargo run` to print each property's schema, `cargo test` to check
//! that the extension is on the property itself.

use std::collections::HashMap;

use serde_json::Value;
use utoipa::{PartialSchema, ToSchema};

#[derive(ToSchema)]
#[allow(dead_code)]
enum Color {
    Red,
    Green,
}

#[derive(ToSchema)]
#[allow(dead_code)]
struct Probe {
    /// A string
    #[schema(extensions(("x-marker" = json!(true))))]
    string: String,
    /// An optional string
    #[schema(extensions(("x-marker" = json!(true))))]
    option_string: Option<String>,
    /// A list of strings
    #[schema(extensions(("x-marker" = json!(true))))]
    vec: Vec<String>,
    /// An optional list of strings
    #[schema(extensions(("x-marker" = json!(true))))]
    option_vec: Option<Vec<String>>,
    /// A component reference
    #[schema(extensions(("x-marker" = json!(true))))]
    reference: Color,
    /// An optional component reference
    #[schema(extensions(("x-marker" = json!(true))))]
    option_reference: Option<Color>,
    /// A list of component references
    #[schema(extensions(("x-marker" = json!(true))))]
    vec_reference: Vec<Color>,
    /// An inlined component
    #[schema(inline, extensions(("x-marker" = json!(true))))]
    inline_reference: Color,
    /// An optional inlined component
    #[schema(inline, extensions(("x-marker" = json!(true))))]
    option_inline_reference: Option<Color>,
    /// A map
    #[schema(extensions(("x-marker" = json!(true))))]
    map: HashMap<String, String>,
    /// Any JSON value
    #[schema(extensions(("x-marker" = json!(true))))]
    value: Value,
    /// A tuple
    #[schema(extensions(("x-marker" = json!(true))))]
    tuple: (String, i32),
}

const FIELDS: [&str; 12] = [
    "string",
    "option_string",
    "vec",
    "option_vec",
    "reference",
    "option_reference",
    "vec_reference",
    "inline_reference",
    "option_inline_reference",
    "map",
    "value",
    "tuple",
];

fn properties() -> Value {
    serde_json::to_value(Probe::schema()).unwrap()["properties"].clone()
}

fn main() {
    let properties = properties();
    for field in FIELDS {
        let property = &properties[field];
        let on_property = property.get("x-marker").is_some();
        println!(
            "{field:<24} {:<12} {}",
            if on_property { "on property" } else { "MISSING" },
            property
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{properties, FIELDS};

    #[test]
    fn every_field_extension_is_on_its_property() {
        let properties = properties();
        let missing: Vec<_> = FIELDS
            .into_iter()
            .filter(|field| properties[field].get("x-marker").is_none())
            .collect();
        assert!(missing.is_empty(), "x-marker missing from: {missing:?}\n{properties:#}");
    }
}
