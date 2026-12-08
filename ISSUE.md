**Title:** `ToSchema` field `extensions` are moved onto child schemas or dropped for non-scalar fields

`#[schema(extensions(...))]` on a named-struct field (added in #1593) only reaches the property's own schema for scalar and tuple fields. For arrays and maps it's applied to the child schemas (`items`, `additionalProperties` / `propertyNames`), and for component fields (referenced or `inline`, nullable or not) and `serde_json::Value` it's dropped. The examples below show each case.

### Repro

https://github.com/John-Paul-R/utoipa-field-extensions-repro, or inline:

```rust
use utoipa::ToSchema;

#[derive(ToSchema)]
enum Color { Red, Green }

#[derive(ToSchema)]
struct Probe {
    #[schema(extensions(("x-marker" = json!(true))))]
    string: String,

    #[schema(extensions(("x-marker" = json!(true))))]
    option_string: Option<String>,

    #[schema(extensions(("x-marker" = json!(true))))]
    vec: Vec<String>,

    #[schema(extensions(("x-marker" = json!(true))))]
    option_vec: Option<Vec<String>>,

    #[schema(extensions(("x-marker" = json!(true))))]
    reference: Color,

    #[schema(extensions(("x-marker" = json!(true))))]
    option_reference: Option<Color>,
}
```

### Actual

Generated properties for `Probe`:

```jsonc
{
  // correct
  "string": { "type": "string", "x-marker": true },
  "option_string": { "type": ["string", "null"], "x-marker": true },

  // extension is on `items`, not the array
  "vec": { "type": "array", "items": { "type": "string", "x-marker": true } },
  "option_vec": { "type": ["array", "null"], "items": { "type": "string", "x-marker": true } },

  // extension is dropped
  "reference": { "$ref": "#/components/schemas/Color" },
  "option_reference": {
    "oneOf": [{ "$ref": "#/components/schemas/Color" }, { "type": "null" }]
  }
}
```

Other field types behave the same way:

```jsonc
{
  // HashMap<String, String>: extension is on `additionalProperties` and `propertyNames`, not the object
  "map": {
    "type": "object",
    "additionalProperties": { "type": "string", "x-marker": true },
    "propertyNames": { "type": "string", "x-marker": true }
  },

  // Vec<Color>: extension is dropped
  "vec_reference": { "type": "array", "items": { "$ref": "#/components/schemas/Color" } },

  // #[schema(inline)] Color: extension is dropped
  "inline_reference": { "type": "string", "enum": ["Red", "Green"] },

  // #[schema(inline)] Option<Color>: extension is dropped
  "option_inline_reference": {
    "oneOf": [{ "type": "string", "enum": ["Red", "Green"] }, { "type": "null" }]
  },

  // serde_json::Value: extension is dropped
  "value": {},

  // (String, i32): correct
  "tuple": { "type": "array", "items": false, "prefixItems": [...], "x-marker": true }
}
```

### Expected

The extension on the property's own schema in every case (examples below). For a plain `$ref`, OpenAPI 3.1 allows sibling keywords next to `$ref` (utoipa already puts `description` there), so the extension can sit next to it. That needs an `extensions` field on `utoipa::openapi::schema::Ref`, which currently has none (unlike `Object`, `Array`, `OneOf` and `AllOf`).

Array:

```json
{ "type": "array", "items": { "type": "string" }, "x-marker": true }
```

Nullable reference:

```json
{
  "oneOf": [{ "$ref": "#/components/schemas/Color" }, { "type": "null" }],
  "x-marker": true
}
```

Plain reference:

```json
{ "$ref": "#/components/schemas/Color", "x-marker": true }
```

### Likely cause

In utoipa-gen 6.0.1, `src/component.rs`:

- Arrays: the array branch [pops the array-level features](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1001-L1011) (`max_items`, `nullable`, `title`, ...) and passes the rest to the item schema. `Extensions` isn't popped, so it's applied to `items`.
- Maps: likewise, the [map branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L941-L967) passes the remaining features, `Extensions` included, to both the `propertyNames` and `additionalProperties` schemas.
- References: the [`RefBuilder` / nullable `OneOfBuilder` branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1345-L1368) only emits `title`, `default`, `read_only` and `write_only`, so `Extensions` is never emitted. `Ref` also has no `extensions` field to emit it to. The [`inline` branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1261-L1290) has the same gap.
- `serde_json::Value`: the [`Value` branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1153-L1163) ignores the remaining features.

### Use case

Marking fields for client generators, e.g. an `Option<Option<T>>` field (serde_with `double_option`), where an explicit `null` means something different from leaving the field out. Many of those fields are enums or lists, so the extension is lost exactly where it's needed.

### Versions

utoipa 6.0.0, utoipa-gen 6.0.1, and `master` at 262f56f; rustc 1.97 stable (same on nightly).
