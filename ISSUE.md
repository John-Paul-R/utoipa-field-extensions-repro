**Title:** Field `extensions` in `ToSchema` land on `items` for arrays and maps, and are dropped for references

`#[schema(extensions(...))]` on a named-struct field (added in #1593) only ends up on the property's schema when the field is a scalar (or a tuple). For a `Vec<T>` field the extension is applied to `items` instead of the array, for a map it's applied to `additionalProperties` and `propertyNames`, and for a field whose type is a component (`$ref` or `inline`, nullable or not) or `serde_json::Value` it's dropped entirely.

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

| field | result |
|---|---|
| `string`, `option_string` | `{"type": "string", "x-marker": true}` (correct) |
| `vec`, `option_vec` | `{"type": "array", "items": {"type": "string", "x-marker": true}}`: on `items` |
| `reference` | `{"$ref": "#/components/schemas/Color"}`: dropped |
| `option_reference` | `{"oneOf": [{"$ref": "#/components/schemas/Color"}, {"type": "null"}]}`: dropped |

Other field types behave the same way:

| field type | result |
|---|---|
| `HashMap<String, String>` | `{"type": "object", "additionalProperties": {"type": "string", "x-marker": true}, "propertyNames": {"type": "string", "x-marker": true}}`: on both children |
| `Vec<Color>` | `{"type": "array", "items": {"$ref": "#/components/schemas/Color"}}`: dropped |
| `#[schema(inline)] Color` | `{"type": "string", "enum": ["Red", "Green"]}`: dropped |
| `#[schema(inline)] Option<Color>` | `{"oneOf": [{"type": "string", "enum": [...]}, {"type": "null"}]}`: dropped |
| `serde_json::Value` | `{}`: dropped |
| `(String, i32)` | `{"type": "array", "prefixItems": [...], "x-marker": true}` (correct) |

**Expected:** the extension on the property's own schema in every case, e.g. `{"type": "array", "items": {...}, "x-marker": true}` and `{"oneOf": [...], "x-marker": true}`. For a plain `$ref`, OpenAPI 3.1 allows sibling keywords next to `$ref` (utoipa already puts `description` there), so `{"$ref": "...", "x-marker": true}` would work. That needs an `extensions` field on `utoipa::openapi::schema::Ref`, which currently has none (unlike `Object`, `Array`, `OneOf` and `AllOf`).

**Likely cause** (utoipa-gen 6.0.1, `src/component.rs`):
- Arrays: the array branch [pops the array-level features](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1001-L1011) (`max_items`, `nullable`, `title`, ...) and passes the rest to the item schema. `Extensions` isn't popped, so it's applied to `items`.
- Maps: likewise, the [map branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L941-L967) passes the remaining features, `Extensions` included, to both the `propertyNames` and `additionalProperties` schemas.
- References: the [`RefBuilder` / nullable `OneOfBuilder` branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1345-L1368) only emits `title`, `default`, `read_only` and `write_only`, so `Extensions` is never emitted. `Ref` also has no `extensions` field to emit it to. The [`inline` branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1261-L1290) has the same gap.
- `serde_json::Value`: the [`Value` branch](https://github.com/juhaku/utoipa/blob/utoipa-gen-6.0.1/utoipa-gen/src/component.rs#L1153-L1163) ignores the remaining features.

**Use case:** marking fields for client generators, e.g. an `Option<Option<T>>` field (serde_with `double_option`), where an explicit `null` means something different from leaving the field out. Many of those fields are enums or lists, so the extension is lost exactly where it's needed.

**Versions:** utoipa 6.0.0, utoipa-gen 6.0.1, and `master` at 262f56f; rustc 1.97 stable (same on nightly).
