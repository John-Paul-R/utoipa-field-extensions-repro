# utoipa field `extensions` repro

Minimal reproduction for `#[schema(extensions(...))]` on `ToSchema` named-struct fields (utoipa 6.0, utoipa-gen 6.0.1): the extension lands on the property only for scalar and tuple fields. For arrays it moves onto `items`, for maps onto `additionalProperties` and `propertyNames`, and for component references (inline or not) and `serde_json::Value` it's dropped.

```console
$ cargo run
string                   on property  {"description":"A string","type":"string","x-marker":true}
option_string            on property  {"description":"An optional string","type":["string","null"],"x-marker":true}
vec                      MISSING      {"description":"A list of strings","items":{"type":"string","x-marker":true},"type":"array"}
option_vec               MISSING      {"description":"An optional list of strings","items":{"type":"string","x-marker":true},"type":["array","null"]}
reference                MISSING      {"$ref":"#/components/schemas/Color","description":"A component reference"}
option_reference         MISSING      {"oneOf":[{"$ref":"#/components/schemas/Color","description":"An optional component reference"},{"type":"null"}]}
vec_reference            MISSING      {"description":"A list of component references","items":{"$ref":"#/components/schemas/Color"},"type":"array"}
inline_reference         MISSING      {"allOf":[{"enum":["Red","Green"],"type":"string"},{"description":"An inlined component","type":"object"}]}
option_inline_reference  MISSING      {"description":"An optional inlined component","oneOf":[{"enum":["Red","Green"],"type":"string"},{"type":"null"}]}
map                      MISSING      {"additionalProperties":{"type":"string","x-marker":true},"description":"A map","propertyNames":{"type":"string","x-marker":true},"type":"object"}
value                    MISSING      {"description":"Any JSON value"}
tuple                    on property  {"description":"A tuple","items":false,"prefixItems":[{"type":"string"},{"format":"int32","type":"integer"}],"type":"array","x-marker":true}

$ cargo test
...
x-marker missing from: ["vec", "option_vec", "reference", "option_reference", "vec_reference", "inline_reference", "option_inline_reference", "map", "value"]
```

See [ISSUE.md](ISSUE.md) for the bug report.
