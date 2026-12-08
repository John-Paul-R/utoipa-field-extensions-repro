**Title:** `ToSchema` field `extensions` are moved onto child schemas or dropped for non-scalar fields

`#[schema(extensions(...))]` on a named-struct field (added in #1593) only reaches the property's own schema for scalar and tuple fields. For arrays and maps it's applied to the child schemas (`items`, `additionalProperties` / `propertyNames`), and for component fields (referenced or `inline`, nullable or not) and `serde_json::Value` it's dropped. The tables below show each case.

**Repro:** https://github.com/John-Paul-R/utoipa-field-extensions-repro, or inline:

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

Generated properties (doc comments omitted):

| field | generated result | problem |
|---|---|---|
| `string`, `option_string` | `{"type": "string", "x-marker": true}` | none |
| `vec`, `option_vec` | `{"type": "array", "items": {"type": "string", "x-marker": true}}` | extension is on `items`, not the array |
| `reference` | `{"$ref": "#/components/schemas/Color"}` | extension is dropped |
| `option_reference` | `{"oneOf": [{"$ref": "#/components/schemas/Color"}, {"type": "null"}]}` | extension is dropped |

Other field types behave the same way:

| field type | generated result | problem |
|---|---|---|
| `HashMap<String, String>` | `{"type": "object", "additionalProperties": {"type": "string", "x-marker": true}, "propertyNames": {"type": "string", "x-marker": true}}` | extension is on `additionalProperties` and `propertyNames`, not the object |
| `Vec<Color>` | `{"type": "array", "items": {"$ref": "#/components/schemas/Color"}}` | extension is dropped |
| `#[schema(inline)] Color` | `{"type": "string", "enum": ["Red", "Green"]}` | extension is dropped |
| `#[schema(inline)] Option<Color>` | `{"oneOf": [{"type": "string", "enum": [...]}, {"type": "null"}]}` | extension is dropped |
| `serde_json::Value` | `{}` | extension is dropped |
| `(String, i32)` | `{"type": "array", "prefixItems": [...], "x-marker": true}` | none |

**Expected:** the extension on the property's own schema in every case. For a plain `$ref`, OpenAPI 3.1 allows sibling keywords next to `$ref` (utoipa already puts `description` there), so the extension can sit next to it. That needs an `extensions` field on `utoipa::openapi::schema::Ref`, which currently has none (unlike `Object`, `Array`, `OneOf` and `AllOf`).

Expected properties for `Probe`:

```json
{
  "string": { "type": "string", "x-marker": true },
  "option_string": { "type": ["string", "null"], "x-marker": true },
  "vec": { "type": "array", "items": { "type": "string" }, "x-marker": true },
  "option_vec": { "type": ["array", "null"], "items": { "type": "string" }, "x-marker": true },
  "reference": { "$ref": "#/components/schemas/Color", "x-marker": true },
  "option_reference": {
    "oneOf": [{ "$ref": "#/components/schemas/Color" }, { "type": "null" }],
    "x-marker": true
  }
}
```

The other field types should follow the same rule, e.g. for `HashMap<String, String>`:

```json
{
  "type": "object",
  "additionalProperties": { "type": "string" },
  "propertyNames": { "type": "string" },
  "x-marker": true
}
```

**Likely cause** (utoipa-gen 6.0.1, `src/component.rs`):
- Arrays: the array branch [pops the array-level features](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1001-L1011) (`max_items`, `nullable`, `title`, ...) and passes the rest to the item schema. `Extensions` isn't popped, so it's applied to `items`.
- Maps: likewise, the [map branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L941-L967) passes the remaining features, `Extensions` included, to both the `propertyNames` and `additionalProperties` schemas.
- References: the [`RefBuilder` / nullable `OneOfBuilder` branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1345-L1368) only emits `title`, `default`, `read_only` and `write_only`, so `Extensions` is never emitted. `Ref` also has no `extensions` field to emit it to. The [`inline` branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1261-L1290) has the same gap.
- `serde_json::Value`: the [`Value` branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1153-L1163) ignores the remaining features.

**Use case:** marking fields for client generators, e.g. an `Option<Option<T>>` field (serde_with `double_option`), where an explicit `null` means something different from leaving the field out. Many of those fields are enums or lists, so the extension is lost exactly where it's needed.

**Versions:** utoipa 6.0.0, utoipa-gen 6.0.1, and `master` at 262f56f; rustc 1.97 stable (same on nightly).
